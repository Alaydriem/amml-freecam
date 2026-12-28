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
    FakeControlsTable::press(FakeControlsTable::id_of("toggle").unwrap(), 0);
    rig.frame();
}

fn state() -> ControlUpdate {
    FakeControlsTable::states().pop().unwrap()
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
    assert_eq!(published.len(), 1);
    // the id of the keybind, so the control takes the place of its automatic button
    assert_eq!(published[0].id, FreecamAction::Toggle.name());
    // a control the manager refuses, for its label or its symbol, is listed as published but has no number
    assert!(published.iter().all(|control| FakeControlsTable::id_of(&control.id).is_some()), "{:?}", rig.game.logs());
    assert!(!published[0].icon.is_empty());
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
