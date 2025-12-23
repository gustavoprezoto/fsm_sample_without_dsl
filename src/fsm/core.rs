// use rust_fsm::StateMachineImpl;
// use crate::fsm::core::State::{Idle, PrintingReport, Selling};
//
// #[derive(Debug, Clone, Copy)]
// pub enum Input {
//     SelectSell,
//     SelectPrintReport,
//     BackToMenu,
// }
//
// #[derive(Debug, Clone, Copy, PartialEq)]
// pub enum State {
//     Idle,
//     Selling,
//     PrintingReport,
// }
//
// #[derive(Debug, Clone, Copy, PartialEq)]
// pub enum Output {
//     ChangeToSellingScreen,
//     ChangeToPrintReportScreen,
// }
//
// pub struct CoreFsm {}
//
// impl StateMachineImpl for CoreFsm {
//     type Input = Input;
//     type State = State;
//     type Output = Output;
//
//     const INITIAL_STATE: Self::State = Idle;
//
//     fn transition(state: &Self::State, input: &Self::Input) -> Option<Self::State> {
//         match (state, input) {
//             (Idle, Input::SelectSell) => Some(Selling),
//             (Idle, Input::SelectPrintReport) => Some(PrintingReport),
//
//             _ => None,
//         }
//     }
//
//     fn output(state: &Self::State, input: &Self::Input) -> Option<Self::Output> {
//         match (state, input) {
//             (Idle, Input::SelectPrintReport) => Some(Output::ChangeToPrintReportScreen),
//             (Idle, Input::SelectSell) => Some(Output::ChangeToSellingScreen),
//
//             _ => None,
//         }
//     }
// }
