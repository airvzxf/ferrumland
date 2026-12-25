//! What the service does with an account, without HTTP or HTML.

use crate::{
    dates::Day,
    error::Error,
    limits::{Counter, Limits},
    names, secret,
    store::{Due, Store, User},
};
use auth_common::AuthToken;
use censor::Censor;
use std::{
    collections::HashMap,
    net::IpAddr,
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tracing::{info, warn};
use uuid::Uuid;

const TOKEN_LIFE: Duration = Duration::from_secs(60);
/// For how long the same form sent again gives a new code: see [`Repeats`].
const REPEAT_TIME: Duration = Duration::from_secs(10 * 60);
/// Each hash takes 20 MiB and a whole processor.
const HASHES_AT_ONCE: usize = 2;
const HASHES_WAITING: usize = 32;

/// What tells the time for the limits and the tokens.
pub type Clock = Box<dyn Fn() -> Instant + Send + Sync>;

/// The proof that somebody knew the password, which the game gives to the
/// server that the player enters.
struct Token {
    uuid: Uuid,
    /// The hash of the password that made it. When it is not the one of the
    /// account any more, the password changed or the account was deleted, here
    /// or by a command of the owner, and the token does not work. Nor does it
    /// while the account waits to be deleted.
    pwhash: String,
    made: Instant,
}

/// What is needed to know that a form is the same one again.
///
/// With a double click, or when the connection drops, the browser sends the
/// form twice, throws away the first answer and shows the second. That one
/// would be an error, because the name is taken or the code is used, and nobody
/// would ever see the recovery code of the first. So, for a while, who sends
/// the same again gets a new code. Or the same page, when it had no code.
#[derive(Default)]
struct Repeats {
    /// When each account was created.
    created: HashMap<Uuid, Instant>,
    /// When each account was recovered the last time, and the hash of the code
    /// that it used.
    recovered: HashMap<Uuid, (Instant, String)>,
    /// The same for when its deletion was cancelled the last time, with the
    /// hash of the password or of the code that it used.
    kept: HashMap<Uuid, (Instant, String)>,
}

impl Repeats {
    fn forget(&mut self, uuid: Uuid) {
        self.created.remove(&uuid);
        self.recovered.remove(&uuid);
        self.kept.remove(&uuid);
    }

    fn forget_old(&mut self, now: Instant) {
        self.created.retain(|_, when| is_recent(*when, now));
        self.recovered.retain(|_, (when, _)| is_recent(*when, now));
        self.kept.retain(|_, (when, _)| is_recent(*when, now));
    }
}

fn is_recent(when: Instant, now: Instant) -> bool { now.duration_since(when) < REPEAT_TIME }

/// How somebody proved that an account is theirs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Proof {
    Password,
    Code,
}

/// Tries what somebody wrote as the password and, only if it looks like one, as
/// the recovery code. It hashes.
fn find_proof(pwhash: &str, recovery_hash: &str, secret: &str) -> Option<Proof> {
    let code = secret::normalize_code(secret);
    if secret::matches(pwhash, &secret::net_prehash(secret)) {
        Some(Proof::Password)
    } else if secret::is_code(&code) && secret::matches(recovery_hash, &code) {
        Some(Proof::Code)
    } else {
        None
    }
}

/// Refuses an account that waits to be deleted. Call it only after checking the
/// password or the code: nobody else may know that it waits.
fn check_open(user: &User) -> Result<(), Error> {
    user.waits_until
        .map_or(Ok(()), |day| Err(Error::Waits(day)))
}

fn wrong_secret() -> Error {
    info!("wrong name, password or recovery code");
    Error::WrongSecret
}

/// A new recovery code. While it exists nobody else gets one: see
/// [`Service::give_code`].
pub struct Code {
    pub text: String,
    _turn: OwnedSemaphorePermit,
}

pub struct Service {
    store: Store,
    banned: Censor,
    clock: Clock,
    tokens: Mutex<HashMap<AuthToken, Token>>,
    secrets: Mutex<Counter>,
    attempts: Mutex<Counter>,
    accounts: Mutex<Counter>,
    accounts_total: usize,
    repeats: Mutex<Repeats>,
    /// The turn of [`Service::give_code`].
    codes: Arc<Semaphore>,
    /// A place for each request that hashes or waits for it.
    places: Arc<Semaphore>,
    hashing: Arc<Semaphore>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().expect("nothing panics while it has a lock")
}

impl Service {
    pub fn new(store: Store, banned_words: Vec<String>, limits: Limits, clock: Clock) -> Self {
        Self {
            store,
            banned: Censor::Custom(banned_words.into_iter().collect()),
            clock,
            tokens: Mutex::default(),
            secrets: Mutex::new(Counter::new(limits.secrets)),
            attempts: Mutex::new(Counter::new(limits.attempts)),
            accounts: Mutex::new(Counter::new(limits.accounts)),
            accounts_total: limits.accounts_total,
            repeats: Mutex::default(),
            codes: Arc::new(Semaphore::new(1)),
            places: Arc::new(Semaphore::new(HASHES_AT_ONCE + HASHES_WAITING)),
            hashing: Arc::new(Semaphore::new(HASHES_AT_ONCE)),
        }
    }

    pub fn banned(&self) -> &Censor { &self.banned }

    /// Runs something that hashes, out of the async threads.
    pub async fn work<T: Send + 'static>(
        self: &Arc<Self>,
        job: impl FnOnce(&Self) -> Result<T, Error> + Send + 'static,
    ) -> Result<T, Error> {
        let place = self.place()?;
        self.run(place, job).await
    }

    /// Runs, as [`work`](Self::work), something that can give a recovery code,
    /// but one at a time and in the order they arrive.
    ///
    /// When a form comes twice, the browser shows the answer to the last one,
    /// so that has to be the last one to change the code. The turn goes
    /// with the code, so it lasts until the page that shows it is made.
    pub async fn give_code(
        self: &Arc<Self>,
        job: impl FnOnce(&Self) -> Result<Option<String>, Error> + Send + 'static,
    ) -> Result<Option<Code>, Error> {
        let place = self.place()?;
        let turn = self.codes.clone().acquire_owned().await;
        let turn = turn.expect("nobody closes the semaphore");
        self.run(place, move |service| {
            Ok(job(service)?.map(|text| Code { text, _turn: turn }))
        })
        .await
    }

    fn place(&self) -> Result<OwnedSemaphorePermit, Error> {
        self.places.clone().try_acquire_owned().map_err(|_| {
            info!("limit reached: too many requests wait for a hash");
            Error::Busy
        })
    }

    async fn run<T: Send + 'static>(
        self: &Arc<Self>,
        place: OwnedSemaphorePermit,
        job: impl FnOnce(&Self) -> Result<T, Error> + Send + 'static,
    ) -> Result<T, Error> {
        let turn = self.hashing.clone().acquire_owned().await;
        let service = self.clone();
        tokio::task::spawn_blocking(move || {
            // They belong to the job: it goes on when the caller hangs up, and until it
            // ends nobody else can take its turn.
            let _permits = (place, turn);
            job(&service)
        })
        .await
        .unwrap_or(Err(Error::Internal))
    }

    /// Counts a call that checks a password or a recovery code.
    pub fn count_secret(&self, address: IpAddr) -> Result<(), Error> {
        self.count(&self.secrets, address)
    }

    /// Counts an attempt to create an account.
    pub fn count_attempt(&self, address: IpAddr) -> Result<(), Error> {
        self.count(&self.attempts, address)
    }

    fn count(&self, counter: &Mutex<Counter>, address: IpAddr) -> Result<(), Error> {
        if !lock(counter).allow(address, (self.clock)()) {
            info!("limit reached: too many calls from an address");
            return Err(Error::TooManyCalls);
        }
        Ok(())
    }

    /// Creates an account and gives its recovery code. It hashes: call it from
    /// [`give_code`](Self::give_code).
    pub fn create(&self, address: IpAddr, name: &str, password: &str) -> Result<String, Error> {
        // First of all, because the same form again is not a new account for the
        // limits.
        if let Some(user) = self.store.user(name)? {
            return self.create_again(&user, password);
        }
        self.check_room(&lock(&self.accounts), address)?;
        let code = secret::new_code();
        let pwhash = secret::hash(&secret::net_prehash(password));
        let recovery_hash = secret::hash(&secret::normalize_code(&code));

        // One lock from the check to the count: of many requests at once, only as many
        // as the limit says can create an account.
        let mut accounts = lock(&self.accounts);
        self.check_room(&accounts, address)?;
        let uuid = self.store.insert(name, &pwhash, &recovery_hash)?;
        let now = (self.clock)();
        accounts.add(address, now);
        lock(&self.repeats).created.insert(uuid, now);
        info!("account created");
        Ok(code)
    }

    /// Gives a new code to who sends again the form that created the account:
    /// see [`Repeats`]. For anybody else the name is taken.
    fn create_again(&self, user: &User, password: &str) -> Result<String, Error> {
        let created = lock(&self.repeats).created.get(&user.uuid).copied();
        // In this order: most of the times it answers without hashing.
        if !created.is_some_and(|when| is_recent(when, (self.clock)()))
            || user.waits_until.is_some()
            || !secret::matches(&user.pwhash, &secret::net_prehash(password))
        {
            return Err(Error::NameTaken);
        }
        self.change_code(user, &user.pwhash)?
            .ok_or(Error::NameTaken)
    }

    /// Changes the hash of the password and the code, and gives the new code,
    /// or nothing if the account changed since `user` was read.
    fn change_code(&self, user: &User, pwhash: &str) -> Result<Option<String>, Error> {
        let code = secret::new_code();
        let recovery_hash = secret::hash(&secret::normalize_code(&code));
        let changed = self.store.set_hashes(user, pwhash, &recovery_hash)?;
        if changed {
            info!("new recovery code");
        }
        Ok(changed.then_some(code))
    }

    fn check_room(&self, accounts: &Counter, address: IpAddr) -> Result<(), Error> {
        let now = (self.clock)();
        if !accounts.has_room(address, now) || accounts.total(now) >= self.accounts_total {
            info!("limit reached: too many new accounts");
            return Err(Error::TooManyAccounts);
        }
        Ok(())
    }

    /// The account with this name and password, when somebody can use it. It
    /// hashes.
    ///
    /// The answer is faster when the name does not exist. That gives nothing
    /// away: the form to create an account says too whether a name is taken.
    fn check_password(&self, name: &str, prehash: &str) -> Result<User, Error> {
        match self.store.user(name)? {
            Some(user) if secret::matches(&user.pwhash, prehash) => {
                check_open(&user)?;
                Ok(user)
            },
            _ => {
                info!("wrong name or password");
                Err(Error::WrongPassword)
            },
        }
    }

    /// Gives a token to who knows the password. It hashes.
    pub fn sign_in(&self, name: &str, prehash: &str) -> Result<AuthToken, Error> {
        let user = self.check_password(name, prehash)?;
        if self.store.mark_used(&user).is_err() {
            // It is not worth keeping a player out. The error is in the log already.
            warn!("could not write that the account was used today");
        }
        Ok(self.new_token(user))
    }

    /// Gives a token for the account as it was when its password was checked.
    fn new_token(&self, User { uuid, pwhash, .. }: User) -> AuthToken {
        let made = (self.clock)();
        let token = AuthToken::generate();
        lock(&self.tokens).insert(token, Token { uuid, pwhash, made });
        token
    }

    /// Says whose the token is, only once.
    pub fn verify(&self, token: AuthToken) -> Result<Uuid, Error> {
        let token = lock(&self.tokens).remove(&token);
        let token = token.ok_or(Error::InvalidToken)?;
        let valid = (self.clock)().duration_since(token.made) < TOKEN_LIFE
            && self.store.can_enter(token.uuid, &token.pwhash)?;
        valid.then_some(token.uuid).ok_or(Error::InvalidToken)
    }

    pub fn uuid(&self, name: &str) -> Result<Uuid, Error> {
        let user = self.store.user(name)?.ok_or(Error::UnknownUser)?;
        Ok(user.uuid)
    }

    pub fn name(&self, uuid: Uuid) -> Result<String, Error> {
        self.store.name(uuid)?.ok_or(Error::UnknownUser)
    }

    /// It hashes.
    pub fn change_password(&self, name: &str, old: &str, new: &str) -> Result<(), Error> {
        let user = self.check_password(name, &secret::net_prehash(old))?;
        let pwhash = secret::hash(&secret::net_prehash(new));
        if !self.store.set_hashes(&user, &pwhash, &user.recovery_hash)? {
            return Err(Error::WrongPassword);
        }
        lock(&self.repeats).forget(user.uuid);
        info!("password changed");
        Ok(())
    }

    /// Changes the password and the recovery code, and gives the new code. It
    /// hashes: call it from [`give_code`](Self::give_code).
    pub fn recover(&self, name: &str, code: &str, new: &str) -> Result<String, Error> {
        let wrong = || {
            info!("wrong name or recovery code");
            Error::WrongCode
        };
        let code = secret::normalize_code(code);
        let user = self.store.user(name)?.ok_or_else(wrong)?;
        if !secret::matches(&user.recovery_hash, &code) {
            return self.recover_again(&user, &code, new)?.ok_or_else(wrong);
        }
        check_open(&user)?;
        let pwhash = secret::hash(&secret::net_prehash(new));
        let new_code = self.change_code(&user, &pwhash)?.ok_or(Error::WrongCode)?;
        let used = ((self.clock)(), user.recovery_hash);
        lock(&self.repeats).recovered.insert(user.uuid, used);
        info!("account recovered");
        Ok(new_code)
    }

    /// Gives a new code to who sends again the form of the last recovery: see
    /// [`Repeats`]. The password is already the new one, and does not change.
    fn recover_again(&self, user: &User, code: &str, new: &str) -> Result<Option<String>, Error> {
        let used = lock(&self.repeats).recovered.get(&user.uuid).cloned();
        let same = used.is_some_and(|(when, hash)| {
            is_recent(when, (self.clock)())
                && user.waits_until.is_none()
                && secret::matches(&hash, code)
                && secret::matches(&user.pwhash, &secret::net_prehash(new))
        });
        if !same {
            return Ok(None);
        }
        self.change_code(user, &user.pwhash)
    }

    /// Asks for the deletion of the account, with its password or its recovery
    /// code, and gives the last day to cancel it. Who asks again gets the same
    /// day. It hashes.
    pub fn delete(&self, name: &str, secret: &str) -> Result<Day, Error> {
        let user = self.store.user(name)?.ok_or_else(wrong_secret)?;
        find_proof(&user.pwhash, &user.recovery_hash, secret).ok_or_else(wrong_secret)?;
        let last_day = self.store.ask_deletion(&user)?.ok_or(Error::WrongSecret)?;
        lock(&self.repeats).forget(user.uuid);
        info!("deletion asked for");
        Ok(last_day)
    }

    /// Cancels the deletion of the account, with its password or its recovery
    /// code, and changes the password. It hashes: call it from
    /// [`give_code`](Self::give_code).
    ///
    /// The code can be used only once, so with it there is a new one to give.
    /// With the password there is none: a code can always take the account
    /// back, and somebody who only stole the password must not get it.
    pub fn keep(&self, name: &str, secret: &str, new: &str) -> Result<Option<String>, Error> {
        let user = self.store.user(name)?.ok_or_else(wrong_secret)?;
        let Some(proof) = find_proof(&user.pwhash, &user.recovery_hash, secret) else {
            return self.keep_again(&user, secret, new);
        };
        if user.waits_until.is_none() {
            return Err(Error::NothingToCancel);
        }
        let prehash = secret::net_prehash(new);
        // Somebody else may know the current one, and would ask for the deletion again.
        if secret::matches(&user.pwhash, &prehash) {
            return Err(Error::PasswordSame);
        }
        let pwhash = secret::hash(&prehash);
        let (used, code, recovery_hash) = match proof {
            Proof::Password => (user.pwhash.clone(), None, user.recovery_hash.clone()),
            Proof::Code => {
                let code = secret::new_code();
                let hash = secret::hash(&secret::normalize_code(&code));
                (user.recovery_hash.clone(), Some(code), hash)
            },
        };
        if !self.store.cancel_deletion(&user, &pwhash, &recovery_hash)? {
            return Err(Error::WrongSecret);
        }
        let used = ((self.clock)(), used);
        lock(&self.repeats).kept.insert(user.uuid, used);
        info!("deletion cancelled");
        Ok(code)
    }

    /// Answers to who sends again the form that cancelled the deletion: see
    /// [`Repeats`]. The password is already the new one, and does not change.
    fn keep_again(&self, user: &User, secret: &str, new: &str) -> Result<Option<String>, Error> {
        let used = lock(&self.repeats).kept.get(&user.uuid).cloned();
        let proof = used
            .filter(|(when, _)| is_recent(*when, (self.clock)()) && user.waits_until.is_none())
            // It is the hash of only one of the two, so it says which one it was.
            .and_then(|(_, hash)| find_proof(&hash, &hash, secret))
            // At the end: if not, who does not know the old secret would wait longer for the
            // answer when the new password is the current one.
            .filter(|_| secret::matches(&user.pwhash, &secret::net_prehash(new)));
        match proof {
            Some(Proof::Password) => Ok(None),
            Some(Proof::Code) => {
                let code = self.change_code(user, &user.pwhash)?;
                Ok(Some(code.ok_or(Error::WrongSecret)?))
            },
            None => Err(wrong_secret()),
        }
    }

    /// Forgets what is too old to matter. Without it, the memory would grow for
    /// ever.
    pub fn forget_old(&self) {
        let now = (self.clock)();
        lock(&self.tokens).retain(|_, token| now.duration_since(token.made) < TOKEN_LIFE);
        for counter in [&self.secrets, &self.attempts, &self.accounts] {
            lock(counter).forget_old(now);
        }
        lock(&self.repeats).forget_old(now);
    }
}

/// The commands of the owner, who does not need the password of anybody.
///
/// There is none to recover an account: without an e-mail nobody can prove
/// whose it is, so the owner must not be able to give it to somebody.
pub mod owner {
    use super::*;

    /// The new name can be one that looks official, so that only the owner can
    /// give it: a player who writes it on the page is refused.
    pub fn rename(store: &Store, name: &str, new_name: &str) -> Result<(), Error> {
        names::check_format(new_name)?;
        store.rename(name, new_name)?;
        info!("account renamed");
        Ok(())
    }

    /// Deletes the accounts whose time has come: the ones that waited for it,
    /// and the ones that nobody uses.
    pub fn delete_due(store: &Store) -> Result<(), Error> {
        let Due { asked, unused } = store.delete_due()?;
        info!("accounts deleted: {asked} that waited for it, {unused} that nobody used");
        Ok(())
    }

    /// At once, without the days that the page gives to cancel it.
    pub fn delete(store: &Store, name: &str) -> Result<(), Error> {
        let user = store.user(name)?.ok_or(Error::UnknownUser)?;
        // `false`: the account changed since the line above.
        if !store.delete(&user)? {
            return Err(Error::Busy);
        }
        info!("account deleted");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        future::{Future, poll_fn},
        pin::pin,
        task::Poll,
        time::SystemTime,
    };

    fn service() -> (Arc<Service>, tempfile::TempDir) {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::create(folder.path(), Box::new(SystemTime::now)).unwrap();
        let service = Service::new(store, Vec::new(), Limits::default(), Box::new(Instant::now));
        (Arc::new(service), folder)
    }

    #[tokio::test]
    async fn too_many_requests_that_wait_are_refused() {
        let (service, _folder) = service();
        let all = u32::try_from(HASHES_AT_ONCE + HASHES_WAITING).unwrap();
        let places = service.places.acquire_many(all).await.unwrap();
        assert_eq!(service.work(|_| Ok(())).await, Err(Error::Busy));
        drop(places);
        assert_eq!(service.work(|_| Ok(())).await, Ok(()));
    }

    #[tokio::test]
    async fn a_job_keeps_its_turn_when_the_caller_hangs_up() {
        let (service, _folder) = service();
        let (started, has_started) = tokio::sync::oneshot::channel();
        let (finish, may_finish) = std::sync::mpsc::channel::<()>();
        let caller = tokio::spawn({
            let service = service.clone();
            async move {
                let job = move |_: &Service| {
                    started.send(()).unwrap();
                    may_finish.recv().unwrap();
                    Ok(Some(String::new()))
                };
                service.give_code(job).await.map(drop)
            }
        });
        has_started.await.unwrap();
        caller.abort();
        assert!(caller.await.unwrap_err().is_cancelled());
        assert_eq!(service.hashing.available_permits(), HASHES_AT_ONCE - 1);
        assert_eq!(service.codes.available_permits(), 0);

        finish.send(()).unwrap();
        let all = u32::try_from(HASHES_AT_ONCE).unwrap();
        drop(service.hashing.acquire_many(all).await.unwrap());
        drop(service.codes.acquire().await.unwrap());
    }

    #[tokio::test]
    async fn a_code_waits_until_the_page_before_it_is_made() {
        let (service, _folder) = service();
        let first = service.give_code(|_| Ok(Some("first".into()))).await;
        let first = first.ok().flatten().unwrap();
        let mut second = pin!(service.give_code(|_| Ok(Some("second".into()))));
        let waits = poll_fn(|context| Poll::Ready(second.as_mut().poll(context).is_pending()));
        assert!(waits.await);
        // It did not even begin, and others can hash.
        assert_eq!(service.hashing.available_permits(), HASHES_AT_ONCE);
        assert_eq!(service.work(|_| Ok(())).await, Ok(()));

        assert_eq!(first.text, "first");
        drop(first);
        assert_eq!(second.await.ok().flatten().unwrap().text, "second");

        // Without a code there is no page to wait for.
        assert!(service.give_code(|_| Ok(None)).await.is_ok());
        assert_eq!(service.codes.available_permits(), 1);
    }

    #[test]
    fn many_accounts_at_once_do_not_pass_the_limit() {
        let (service, _folder) = service();
        let address = IpAddr::from([192, 0, 2, 1]);
        let created = std::thread::scope(|scope| {
            let threads: Vec<_> = (0..6)
                .map(|n| {
                    let service = &service;
                    scope.spawn(move || service.create(address, &format!("name{n}"), "password"))
                })
                .collect();
            threads
                .into_iter()
                .map(|thread| thread.join().unwrap())
                .filter(Result::is_ok)
                .count()
        });
        assert_eq!(created, 3);
    }

    #[test]
    fn a_name_is_only_for_one_of_two_at_once() {
        let (service, _folder) = service();
        let results = std::thread::scope(|scope| {
            [("Somebody", 1), ("sOMEBODY", 2)]
                .map(|(name, n)| {
                    let service = &service;
                    let address = IpAddr::from([192, 0, 2, n]);
                    let password = format!("password {n}");
                    scope.spawn(move || service.create(address, name, &password).map(drop))
                })
                .map(|thread| thread.join().unwrap())
        });
        assert!(results.contains(&Ok(())), "{results:?}");
        assert!(results.contains(&Err(Error::NameTaken)), "{results:?}");
    }

    #[test]
    fn a_password_works_once_when_two_change_it_at_once() {
        let (service, _folder) = service();
        let address = IpAddr::from([192, 0, 2, 1]);
        service.create(address, "somebody", "password").unwrap();
        // The second one read the account before the first one changed it.
        let read_before = service.store.user("somebody").unwrap().unwrap();
        service
            .change_password("somebody", "password", "another one")
            .unwrap();
        assert!(!service.store.set_hashes(&read_before, "x", "x").unwrap());
        assert!(!service.store.delete(&read_before).unwrap());
    }

    #[test]
    fn a_sign_in_does_not_survive_a_change_half_way() {
        let (service, _folder) = service();
        let address = IpAddr::from([192, 0, 2, 1]);
        service.create(address, "somebody", "password").unwrap();
        let prehash = secret::net_prehash("password");
        // The password was right, but it changes before the token exists.
        let user = service.check_password("somebody", &prehash).unwrap();
        // Even when the new one is the same.
        service
            .change_password("somebody", "password", "password")
            .unwrap();
        let token = service.new_token(user);
        assert_eq!(service.verify(token), Err(Error::InvalidToken));
        let token = service.sign_in("somebody", &prehash).unwrap();
        assert!(service.verify(token).is_ok());
    }

    /// An account that somebody created with "password", and its code.
    fn service_with_account() -> (Arc<Service>, String, tempfile::TempDir) {
        let (service, folder) = service();
        let address = IpAddr::from([192, 0, 2, 1]);
        let code = service.create(address, "somebody", "password").unwrap();
        (service, code, folder)
    }

    fn waits(service: &Service) -> bool {
        let user = service.store.user("somebody").unwrap().unwrap();
        user.waits_until.is_some()
    }

    /// Of two requests at once, the second one read the account before the
    /// first one changed it.
    #[test]
    fn only_one_of_two_at_once_changes_the_account() {
        let read = |service: &Service| service.store.user("somebody").unwrap().unwrap();

        // The deletion with a code that the form of the new account, sent again,
        // changes.
        let (service, _, _folder) = service_with_account();
        let before = read(&service);
        let address = IpAddr::from([192, 0, 2, 1]);
        let code = service.create(address, "somebody", "password").unwrap();
        assert_eq!(service.store.ask_deletion(&before), Ok(None));

        // And a change of password or a recovery, which write the same.
        let before = read(&service);
        service
            .change_password("somebody", "password", "another one")
            .unwrap();
        assert_eq!(service.store.ask_deletion(&before), Ok(None));
        let before = read(&service);
        service.recover("somebody", &code, "one more").unwrap();
        assert_eq!(service.store.ask_deletion(&before), Ok(None));
        assert!(!waits(&service));
        let before = read(&service);
        let last_day = service.delete("somebody", "one more").unwrap();
        assert_eq!(service.store.set_hashes(&before, "x", "x"), Ok(false));
        assert!(waits(&service));

        // Two deletions: both get the same day.
        assert_eq!(service.store.ask_deletion(&before), Ok(Some(last_day)));

        // The cancellation, with each secret, and another one or a deletion.
        for by_code in [false, true] {
            let (service, code, _folder) = service_with_account();
            let before = read(&service);
            assert_eq!(service.store.cancel_deletion(&before, "x", "x"), Ok(false));
            service.delete("somebody", "password").unwrap();
            let before = read(&service);
            let secret = if by_code { &*code } else { "password" };
            service.keep("somebody", secret, "another one").unwrap();
            assert_eq!(service.store.ask_deletion(&before), Ok(None));
            assert_eq!(service.store.cancel_deletion(&before, "x", "x"), Ok(false));
            assert!(!waits(&service));
            let prehash = secret::net_prehash("another one");
            assert!(service.sign_in("somebody", &prehash).is_ok());
        }
    }

    #[test]
    fn a_sign_in_does_not_survive_a_deletion_half_way() {
        let (service, _, _folder) = service_with_account();
        let prehash = secret::net_prehash("password");
        let user = service.check_password("somebody", &prehash).unwrap();
        service.delete("somebody", "password").unwrap();
        let token = service.new_token(user);
        assert_eq!(service.verify(token), Err(Error::InvalidToken));
        assert!(matches!(
            service.sign_in("somebody", &prehash),
            Err(Error::Waits(_))
        ));
    }

    /// The forms sent again that read the account before it was deleted, but
    /// look at what is remembered after.
    #[test]
    fn a_form_again_does_not_change_an_account_that_waits() {
        let (service, code, _folder) = service_with_account();
        service.recover("somebody", &code, "password").unwrap();
        let before = service.store.user("somebody").unwrap().unwrap();
        let remembered = |service: &Service| {
            let mut repeats = lock(&service.repeats);
            let now = (service.clock)();
            repeats.created.insert(before.uuid, now);
            let used = (now, secret::hash(&secret::normalize_code(&code)));
            repeats.recovered.insert(before.uuid, used.clone());
            repeats.kept.insert(before.uuid, used);
        };
        let used = secret::normalize_code(&code);
        remembered(&service);
        assert!(service.create_again(&before, "password").is_ok());

        let before = service.store.user("somebody").unwrap().unwrap();
        service.delete("somebody", "password").unwrap();
        remembered(&service);
        let after = service.store.user("somebody").unwrap().unwrap();
        for user in [&before, &after] {
            let created = service.create_again(user, "password");
            assert_eq!(created, Err(Error::NameTaken));
            let recovered = service.recover_again(user, &used, "password");
            assert_eq!(recovered, Ok(None));
            let kept = service.keep_again(user, &code, "password");
            assert_eq!(kept, Err(Error::WrongSecret));
        }
        assert!(waits(&service));
    }

    /// If the answer took longer, it would say to somebody without the old
    /// secret that they guessed the current password.
    #[test]
    fn a_cancellation_again_looks_at_the_old_secret_first() {
        let (service, _, _folder) = service_with_account();
        service.delete("somebody", "password").unwrap();
        service.keep("somebody", "password", "another one").unwrap();
        for secret in ["wrong one", "0123456789ABCDEFGHJK"] {
            let checks = ["another one", "not this one"].map(|new| {
                let before = secret::CHECKS.get();
                let answer = service.keep("somebody", secret, new);
                assert_eq!(answer, Err(Error::WrongSecret));
                secret::CHECKS.get() - before
            });
            assert_eq!(checks[0], checks[1], "{secret}");
        }
        let again = service.keep("somebody", "password", "another one");
        assert_eq!(again, Ok(None));
    }

    #[test]
    fn a_player_enters_even_if_the_use_cannot_be_written() {
        let (service, _, folder) = service_with_account();
        let db = rusqlite::Connection::open(folder.path().join("accounts.db")).unwrap();
        db.execute_batch(
            "UPDATE users SET last_used = 1;
            CREATE TRIGGER broken BEFORE UPDATE OF last_used ON users
                BEGIN SELECT RAISE(ABORT, 'broken'); END;",
        )
        .unwrap();
        let prehash = secret::net_prehash("password");
        let token = service.sign_in("somebody", &prehash).unwrap();
        assert!(service.verify(token).is_ok());
        assert_eq!(service.store.dates().unwrap()[0].last_used, Some(1));

        db.execute_batch("DROP TRIGGER broken").unwrap();
        service.sign_in("somebody", &prehash).unwrap();
        assert!(service.store.dates().unwrap()[0].last_used > Some(20_000));
    }

    #[test]
    fn what_is_old_is_forgotten() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::create(folder.path(), Box::new(SystemTime::now)).unwrap();
        let start = Instant::now();
        let seconds = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let clock = {
            let seconds = seconds.clone();
            Box::new(move || {
                start + Duration::from_secs(seconds.load(std::sync::atomic::Ordering::SeqCst))
            })
        };
        let service = Service::new(store, Vec::new(), Limits::default(), clock);
        let address = IpAddr::from([192, 0, 2, 1]);
        let code = service.create(address, "somebody", "password").unwrap();
        service.create(address, "another", "password").unwrap();
        service.delete("another", "password").unwrap();
        service.keep("another", "password", "a new one").unwrap();
        service.recover("somebody", &code, "password").unwrap();
        service
            .sign_in("somebody", &secret::net_prehash("password"))
            .unwrap();

        seconds.store(59, std::sync::atomic::Ordering::SeqCst);
        service.forget_old();
        assert_eq!(lock(&service.tokens).len(), 1);
        seconds.store(60, std::sync::atomic::Ordering::SeqCst);
        service.forget_old();
        assert_eq!(lock(&service.tokens).len(), 0);

        let repeats = || {
            let repeats = lock(&service.repeats);
            [
                repeats.created.len(),
                repeats.recovered.len(),
                repeats.kept.len(),
            ]
        };
        seconds.store(599, std::sync::atomic::Ordering::SeqCst);
        service.forget_old();
        assert_eq!(repeats(), [1, 1, 1]);
        seconds.store(600, std::sync::atomic::Ordering::SeqCst);
        service.forget_old();
        assert_eq!(repeats(), [0, 0, 0]);
    }
}
