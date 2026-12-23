## Quest log (ferrumland fork)

## Titles
quest-title-slay = Slay: { $target }
quest-title-escort = Escort { $name } to { $place }
quest-title-message = Tell { $name } a message
quest-title-deliver = Bring { $item } to { $name }
quest-title-fetch = Get { $item } for { $name }
quest-item-gnarling_carving = a Gnarling Carving
quest-item-legoom_leaf = a Legoom Leaf
quest-phase-take_item = You have { $item }: take it to { $name }.
quest-unknown-name = someone
quest-unknown-place = somewhere

## Status
quest-status-active = In progress
quest-status-ready_to_claim = Return to { $name } to claim your reward

## Details
quest-detail-giver = Given by: { $name }
quest-detail-reward = Reward: { $amount } coins
quest-detail-time_left = Time left: { $mins } min
quest-detail-expired = Time is up

## Map markers
hud-map-quest-giver-label = Claim your reward from { $name }
hud-map-quest-spot-label = Find what { $name } needs here

## Chat notices
quest-log-started = New quest: { $title }
quest-log-ready = Target gone: { $title }. Return to claim your reward.
quest-log-ended = Quest finished: { $title }

## Map panel
hud-quest_log-empty = No active quests

## Commands
command-quests-desc = List your active quests
command-quest-desc = Show the details of one of your quests
command-quests-empty = You have no active quests.
command-quests-header = Active quests: { $count }
command-quests-entry = #{ $id } { $title } ({ $status })
command-quest-not_found = You have no active quest with id { $id }.

## HUD tracker
hud-settings-quest_tracker_rows = Quests in tracker
hud-settings-quest_tracker = Show quest tracker
hud-quest_tracker-more = +{ $count } more

## Panel facts
quest-fact-reward = { $amount } coins
quest-fact-reward-thief = { $amount } coins (half, as a known thief)
quest-fact-time_left = { $mins } min
quest-fact-expired = Expired
hud-map-quest-escortee-label = Escort { $name }

## Panel bar
hud-quest_log-sort-default = Default order
hud-quest_log-sort-reward = By reward
hud-quest_log-sort-time = By time left
hud-quest_log-sort-distance = By distance
hud-quest_log-sort-kind = By type
hud-quest_log-sort-status = By status
hud-quest_log-search = Search quests...
hud-quest_log-no_match = No quests match.

## Abandoning a quest (#11)
hud-quest_log-abandon = Abandon quest
command-quest_abandon-desc = Give up one of your quests
command-quest_abandon-done = You abandoned quest #{ $id }.
