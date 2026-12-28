use amm_client::control::{ControlId, ControlKind, ControlSet, ControlSpec, ControlState};
use amm_client::link::ManagerLink;
use freecam_core::structs::FreecamAction;

// freecam's one control on a device outside the game: it turns freecam on and off, and shows whether it flies
pub struct DeckControl {
    set: ControlSet,
}

impl DeckControl {
    // the id is the toggle keybind's, so the control takes the place of its automatic button
    const SPECS: &'static [ControlSpec] = &[ControlSpec {
        icon: Some(include_str!("../../icons/controls/freecam.svg")),
        accent: Some("#6FB3FF"),
        ..ControlSpec::new("toggle", "Freecam", ControlKind::Toggle)
    }];

    pub fn new() -> Self {
        Self { set: ControlSet::new(Self::SPECS) }
    }

    // sends the state when it changed; a manager with no controls gets nothing
    pub fn sync(&mut self, link: &ManagerLink, on: bool, available: bool) {
        let mut state = ControlState::new();
        state.on = on;
        state.available = available;
        self.set.sync(link, &[state]);
    }

    // the action a press of `control` asks for, None for a control freecam did not publish
    pub fn action(&self, control: u16) -> Option<FreecamAction> {
        self.set.action(ControlId(control)).map(|_| FreecamAction::Toggle)
    }
}

impl Default for DeckControl {
    fn default() -> Self {
        Self::new()
    }
}
