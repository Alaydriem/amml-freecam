use amm_client::control::{ControlId, ControlKind, ControlSet, ControlSpec, ControlState};
use amm_client::link::ManagerLink;
use freecam_core::structs::{ActionState, FreecamAction};

// freecam's controls on a device outside the game: freecam itself, and the parts of a flight that need no held key
pub struct DeckControl {
    set: ControlSet,
}

impl DeckControl {
    pub const COUNT: usize = 6;
    const ACCENT: &'static str = "#6FB3FF";

    // the action of each control, in the order of `SPECS`
    pub const ACTIONS: [FreecamAction; Self::COUNT] = [
        FreecamAction::Toggle,
        FreecamAction::Orbit,
        FreecamAction::ToggleBar,
        FreecamAction::ToggleSmooth,
        FreecamAction::AddPoint,
        FreecamAction::DeletePoint,
    ];

    // the ids are the keybinds', so the control of the toggle takes the place of its automatic button
    const SPECS: &'static [ControlSpec; Self::COUNT] = &[
        Self::spec("toggle", "Freecam", ControlKind::Toggle, include_str!("../../icons/controls/freecam.svg")),
        Self::spec("orbit", "Orbit", ControlKind::Toggle, include_str!("../../icons/controls/orbit.svg")),
        Self::spec(
            "toggle_bar",
            "Playback bar",
            ControlKind::Toggle,
            include_str!("../../icons/controls/toggle_bar.svg"),
        ),
        Self::spec(
            "toggle_smooth",
            "Smooth camera",
            ControlKind::Toggle,
            include_str!("../../icons/controls/toggle_smooth.svg"),
        ),
        Self::spec("add_point", "Add point", ControlKind::Button, include_str!("../../icons/controls/add_point.svg")),
        Self::spec(
            "delete_point",
            "Delete point",
            ControlKind::Button,
            include_str!("../../icons/controls/delete_point.svg"),
        ),
    ];

    pub fn new() -> Self {
        Self { set: ControlSet::new(Self::SPECS) }
    }

    // sends the states that changed, one for each of `ACTIONS`; a manager with no controls gets nothing
    pub fn sync(&mut self, link: &ManagerLink, states: [ActionState; Self::COUNT]) {
        let states =
            states.map(|state| ControlState { on: state.on, available: state.available, ..ControlState::new() });
        self.set.sync(link, &states);
    }

    // the action a press of `control` asks for, None for a control freecam did not publish
    pub fn action(&self, control: u16) -> Option<FreecamAction> {
        self.set.action(ControlId(control)).and_then(|index| Self::ACTIONS.get(index).copied())
    }

    const fn spec(id: &'static str, label: &'static str, kind: ControlKind, icon: &'static str) -> ControlSpec {
        ControlSpec { icon: Some(icon), accent: Some(Self::ACCENT), ..ControlSpec::new(id, label, kind) }
    }
}

impl Default for DeckControl {
    fn default() -> Self {
        Self::new()
    }
}
