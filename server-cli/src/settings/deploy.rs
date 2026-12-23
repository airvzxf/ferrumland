//! Checks the settings of `deploy/server`.

use super::{Settings, ShutdownSignal};

#[test]
fn process_settings_are_read() {
    let file = include_str!("../../../deploy/server/process-settings.ron");
    let settings = ron::from_str::<Settings>(file).expect("The program must be able to read them");

    // Without its signal, Podman kills the server before it saves.
    assert!(
        settings
            .shutdown_signals
            .iter()
            .any(|signal| matches!(signal, ShutdownSignal::SIGUSR1)),
        "The server must close with the STOPSIGNAL of the image"
    );

    // The program ignores the names that it does not know.
    let keys = |text: &str| match ron::from_str(text) {
        Ok(ron::Value::Map(map)) => map.keys().cloned().collect::<Vec<_>>(),
        other => panic!("Not a list of settings: {other:?}"),
    };
    let known = keys(&ron::to_string(&Settings::default()).unwrap());
    for key in keys(file) {
        assert!(known.contains(&key), "The program has no setting {key:?}");
    }
}
