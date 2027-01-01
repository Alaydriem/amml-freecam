use amm_client::test_support::{ControlUpdate, FakeControlsTable, FakeTable};
use amm_core::structs::descriptor::Capability;
use amm_core::structs::event::ModEvent;
use amm_core::structs::lease::AcquireOutcome;
use amm_core::structs::registry::ModIndex;
use amml_api::amml_abi::ClientTick;
use amml_api::testing::FakeGame;
use freecam_core::structs::FreecamAction;

use crate::support::FreecamRig;

// freecam linked to a manager that has controls
fn linked() -> FreecamRig {
    let rig = FreecamRig::with_controls();
    rig.frame();
    rig
}

fn press(rig: &FreecamRig) {
    press_of(rig, FreecamAction::Toggle);
}

fn press_of(rig: &FreecamRig, action: FreecamAction) {
    FakeControlsTable::press(FakeControlsTable::id_of(action.name()).unwrap(), 0);
    rig.frame();
}

fn state() -> ControlUpdate {
    state_of(FreecamAction::Toggle)
}

// what the control of `action` shows now
fn state_of(action: FreecamAction) -> ControlUpdate {
    let id = FakeControlsTable::id_of(action.name()).unwrap_or_else(|| panic!("no control {}", action.name()));
    FakeControlsTable::states().into_iter().rfind(|update| update.id == id.0).unwrap()
}

// freecam flying, turned on by its control
fn flying() -> FreecamRig {
    let rig = linked();
    press(&rig);
    rig.frames(2);
    rig
}

fn acquires() -> usize {
    FakeTable::calls().iter().filter(|call| **call == "acquire").count()
}

// another mod holds the camera, so the keyboard's start is refused
fn refused_start() -> FreecamRig {
    let rig = linked();
    FakeTable::set_acquire_outcome(Capability::Camera, AcquireOutcome::Denied { holder: ModIndex(1) });
    rig.toggle_on();
    rig
}

fn leave_world(rig: &mut FreecamRig) {
    rig.world_left();
    rig.set_client(|client| {
        client.local_player = false;
        client.world_active = false;
    });
    rig.game.raise_with_client(&mut ClientTick { header: FakeGame::header::<ClientTick>() });
}

#[test]
fn a_press_turns_it_on_and_the_state_follows() {
    let rig = linked();
    let published = FakeControlsTable::published();
    // the ids of the keybinds, so the control of the toggle takes the place of its automatic button
    let ids: Vec<_> = published.iter().map(|control| control.id.as_str()).collect();
    assert_eq!(ids, ["toggle", "orbit", "toggle_bar", "toggle_smooth", "add_point", "delete_point"]);
    // a control the manager refuses, for its label or its symbol, is listed as published but has no number
    assert!(published.iter().all(|control| FakeControlsTable::id_of(&control.id).is_some()), "{:?}", rig.game.logs());
    assert!(published.iter().all(|control| !control.icon.is_empty()));
    assert!(!state().on && state().available);

    press(&rig);

    assert!(rig.logged("info freecam on free_camera=set"), "{:?}", rig.game.logs());
    assert!(state().on);
    rig.toggle_off();
    assert!(!state().on, "the keyboard turned freecam off and the key did not follow");
}

#[test]
fn a_press_while_freecam_holds_the_input_turns_it_off() {
    let rig = linked();
    rig.toggle_on();
    assert!(state().on, "the keyboard turned freecam on and the key did not follow");

    press(&rig);
    rig.frames(30);

    assert!(rig.logged("info freecam off free_camera=released"), "{:?}", rig.game.logs());
    assert!(!state().on);
}

#[test]
fn it_is_unavailable_out_of_a_world() {
    let mut rig = linked();
    leave_world(&mut rig);
    assert!(!state().available);
    let asked = acquires();

    FakeControlsTable::press(FakeControlsTable::id_of("toggle").unwrap(), 0);
    rig.game.raise_with_client(&mut ClientTick { header: FakeGame::header::<ClientTick>() });

    assert_eq!(acquires(), asked, "a press out of a world asked for the leases");
    rig.set_client(|client| {
        client.local_player = true;
        client.world_active = true;
    });
    rig.frames(3);
    assert!(state().available && !state().on);
    assert!(!rig.logged("info freecam on"), "{:?}", rig.game.logs());
}

#[test]
fn a_press_under_a_game_menu_does_nothing() {
    let mut rig = linked();
    rig.set_client(|client| client.showing_menu = true);
    rig.frame();
    assert!(!state().available);
    let asked = acquires();

    press(&rig);

    assert_eq!(acquires(), asked, "a press under a menu asked for the leases");
    rig.set_client(|client| client.showing_menu = false);
    rig.frames(3);
    assert!(state().available && !state().on);
}

#[test]
fn a_press_with_a_step_does_nothing() {
    let rig = linked();

    FakeControlsTable::press(FakeControlsTable::id_of("toggle").unwrap(), 1);
    rig.frames(3);

    assert!(!state().on);
    assert!(!rig.logged("info freecam on"), "{:?}", rig.game.logs());
}

#[test]
fn a_start_refused_for_the_camera_shows_unavailable_until_the_camera_is_free() {
    let rig = refused_start();
    assert!(!state().on && !state().available);
    let asked = acquires();
    press(&rig);
    assert_eq!(acquires(), asked, "a press on an unavailable key asked for the leases");
    rig.toggle_on();
    assert_eq!(acquires(), asked + 1, "the keyboard could not try again");

    FakeTable::set_acquire_outcome(Capability::Camera, AcquireOutcome::Granted);
    FakeTable::push_event(ModEvent::CapabilityAvailable(Capability::Camera));
    rig.frame();
    assert!(state().available);
    press(&rig);

    assert!(state().on && state().available);
}

#[test]
fn a_disable_clears_the_refused_camera() {
    let rig = refused_start();
    assert!(!state().available);

    FakeTable::push_event(ModEvent::Disabled);
    rig.frames(2);

    assert!(state().available);
}

#[test]
fn a_press_while_freecam_exits_does_nothing() {
    let rig = linked();
    press(&rig);
    press(&rig);
    assert!(state().on && !state().available, "freecam is not in its exit frames");
    let asked = acquires();

    press(&rig);
    rig.frames(30);

    assert_eq!(acquires(), asked, "a press during the exit asked for the leases");
    assert_eq!(rig.lines("info freecam on free_camera=set").len(), 1);
    assert!(!state().on && state().available);
}

#[test]
fn leaving_the_world_while_flying_shows_off_and_unavailable() {
    let mut rig = linked();
    press(&rig);
    assert!(state().on);

    leave_world(&mut rig);

    assert!(!state().on && !state().available);
}

#[test]
fn the_flight_controls_are_unavailable_until_freecam_flies() {
    let rig = linked();
    let flight = [
        FreecamAction::Orbit,
        FreecamAction::ToggleBar,
        FreecamAction::ToggleSmooth,
        FreecamAction::AddPoint,
        FreecamAction::DeletePoint,
    ];

    for action in flight {
        assert!(!state_of(action).available, "{}", action.name());
        press_of(&rig, action);
    }
    press(&rig);
    rig.frames(2);

    // none of the early presses waited for the flight
    assert!(!state_of(FreecamAction::ToggleBar).on);
    assert!(!rig.logged("info path point added"), "{:?}", rig.game.logs());
    for action in [FreecamAction::ToggleBar, FreecamAction::ToggleSmooth, FreecamAction::AddPoint] {
        assert!(state_of(action).available, "{}", action.name());
    }
}

#[test]
fn the_bar_control_opens_and_closes_bar_mode() {
    let rig = flying();
    assert!(!state_of(FreecamAction::ToggleBar).on);

    press_of(&rig, FreecamAction::ToggleBar);
    assert!(state_of(FreecamAction::ToggleBar).on);
    press_of(&rig, FreecamAction::ToggleBar);

    assert!(!state_of(FreecamAction::ToggleBar).on);
}

#[test]
fn the_smooth_control_follows_the_smooth_camera() {
    let rig = flying();
    let before = state_of(FreecamAction::ToggleSmooth).on;

    press_of(&rig, FreecamAction::ToggleSmooth);
    assert_eq!(state_of(FreecamAction::ToggleSmooth).on, !before);
    press_of(&rig, FreecamAction::ToggleSmooth);

    assert_eq!(state_of(FreecamAction::ToggleSmooth).on, before);
}

#[test]
fn the_add_control_adds_a_path_point() {
    let rig = flying();

    press_of(&rig, FreecamAction::AddPoint);
    rig.frames(3);
    assert!(rig.logged("info path point added count=1"), "{:?}", rig.game.logs());
    assert!(!state_of(FreecamAction::DeletePoint).available, "no point is selected");
}

#[test]
fn the_orbit_control_starts_and_stops_an_orbit() {
    let rig = flying();
    assert!(!state_of(FreecamAction::Orbit).available, "the camera is at the player");
    rig.game.real_key(FreecamRig::KEY_W, true);
    // core moves by the clock, so the flight away from the player takes real time
    for _ in 0..300 {
        std::thread::sleep(std::time::Duration::from_millis(5));
        rig.frame();
        if state_of(FreecamAction::Orbit).available {
            break;
        }
    }
    rig.game.real_key(FreecamRig::KEY_W, false);
    rig.frame();
    assert!(state_of(FreecamAction::Orbit).available && !state_of(FreecamAction::Orbit).on);

    press_of(&rig, FreecamAction::Orbit);
    assert!(state_of(FreecamAction::Orbit).on);
    press_of(&rig, FreecamAction::Orbit);
    // the orbit slows to rest over a second
    for _ in 0..300 {
        std::thread::sleep(std::time::Duration::from_millis(5));
        rig.frame();
        if !state_of(FreecamAction::Orbit).on {
            break;
        }
    }

    assert!(!state_of(FreecamAction::Orbit).on);
    assert!(state().on, "freecam still flies after the orbit");
}

#[test]
fn two_controls_pressed_in_one_frame_both_act() {
    let rig = flying();
    let smooth = state_of(FreecamAction::ToggleSmooth).on;

    FakeControlsTable::press(FakeControlsTable::id_of("toggle_smooth").unwrap(), 0);
    press_of(&rig, FreecamAction::ToggleBar);

    assert_eq!(state_of(FreecamAction::ToggleSmooth).on, !smooth);
    assert!(state_of(FreecamAction::ToggleBar).on);
}

#[test]
fn a_game_menu_makes_the_flight_controls_unavailable() {
    let mut rig = flying();

    rig.set_client(|client| client.showing_menu = true);
    rig.frame();
    for action in [FreecamAction::ToggleBar, FreecamAction::ToggleSmooth, FreecamAction::AddPoint] {
        assert!(!state_of(action).available, "{}", action.name());
    }
    press_of(&rig, FreecamAction::ToggleBar);
    rig.set_client(|client| client.showing_menu = false);
    rig.frames(2);

    let bar = state_of(FreecamAction::ToggleBar);
    assert!(bar.available && !bar.on, "a press under a menu opened bar mode");
}
