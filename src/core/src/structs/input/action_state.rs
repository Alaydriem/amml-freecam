// what a control of an action shows outside the game
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionState {
    // the mode the action switches is on; always false for an action that runs once
    pub on: bool,
    // a press would act now
    pub available: bool,
}
