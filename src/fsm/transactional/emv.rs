// use crate::fsm::core::State::{Idle, PrintingReport, Selling};
// use rust_fsm::StateMachineImpl;
// 
// #[derive(Debug, Clone)]
// pub enum Input {
//     InputTransactionAmount {
//         amount: u64,
//     },
//     SelectTransactionMethod {
//         transaction_method: TransactionMethod,
//     },
//     SuccessfullyProcessed,
//     ProcessingError {
//         reason: String,
//     },
// }
// 
// #[derive(Debug, Clone, PartialEq)]
// pub enum State {
//     WaitingAmount,
//     WaitingTransactionMethod,
//     Processing,
//     SuccessfullyProcessed,
//     ProcessingError,
// }
// 
// #[derive(Debug, Clone, PartialEq)]
// pub enum Output {
//     SelectAmount,
//     SelectTransactionMethod,
//     Processing,
//     Finished {
//         transaction_status: TransactionStatus,
//     },
// }
// 
// #[derive(Debug, Clone, PartialEq)]
// pub enum TransactionStatus {
//     Success,
//     Failure { reason: String },
// }
// 
// #[derive(Debug, Clone, Copy, PartialEq)]
// pub enum TransactionMethod {
//     Pix,
//     Emv,
// }
// 
// pub struct EmvFsm {}
// 
// impl StateMachineImpl for EmvFsm {
//     type Input = Input;
//     type State = State;
//     type Output = Output;
// 
//     const INITIAL_STATE: Self::State = State::WaitingAmount;
// 
//     fn transition(state: &Self::State, input: &Self::Input) -> Option<Self::State> {
//         match (state, input) {
//             _ => None,
//         }
//     }
// 
//     fn output(state: &Self::State, input: &Self::Input) -> Option<Self::Output> {
//         match (state, input) {
//             _ => None,
//         }
//     }
// }
