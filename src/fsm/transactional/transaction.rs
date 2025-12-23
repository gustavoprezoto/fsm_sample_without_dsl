use crate::fsm::core::State::{Idle, PrintingReport, Selling};
use rust_fsm::StateMachineImpl;

#[derive(Debug, Clone)]
pub enum Input {
    Start,
    InputTransactionAmount {
        amount: u64,
    },
    SelectTransactionMethod {
        transaction_method: TransactionMethod,
    },
    SuccessfullyProcessed,
    ProcessingError {
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum State {
    Idle,
    WaitingAmount,
    WaitingTransactionMethod {
        amount: u64,
    },
    Processing {
        amount: u64,
        transaction_method: TransactionMethod,
    },
    SuccessfullyProcessed,
    ProcessingError {
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Output {
    SetAmount,
    SelectTransactionMethod {
        available_methods: Vec<TransactionMethod>,
    },
    StartProcessing {
        amount: u64,
        transaction_method: TransactionMethod,
    },
    Finished {
        transaction_status: TransactionStatus,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum TransactionStatus {
    Success,
    Failure { reason: String },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TransactionMethod {
    Pix,
    Emv,
}

pub struct TransactionFsm {}

impl StateMachineImpl for TransactionFsm {
    type Input = Input;
    type State = State;
    type Output = Output;

    const INITIAL_STATE: Self::State = State::Idle;

    fn transition(state: &Self::State, input: &Self::Input) -> Option<Self::State> {
        match (state, input) {
            (State::Idle, Input::Start) => Some(State::WaitingAmount),

            (State::WaitingAmount, Input::InputTransactionAmount { amount }) => {
                Some(State::WaitingTransactionMethod { amount: *amount })
            }

            (
                State::WaitingTransactionMethod { amount },
                Input::SelectTransactionMethod { transaction_method },
            ) => Some(State::Processing {
                amount: *amount,
                transaction_method: *transaction_method,
            }),

            (State::Processing { .. }, Input::ProcessingError { reason }) => {
                Some(State::ProcessingError {
                    reason: reason.clone(),
                })
            }
            (State::Processing { .. }, Input::SuccessfullyProcessed) => {
                Some(State::SuccessfullyProcessed)
            }

            _ => None,
        }
    }

    fn output(state: &Self::State, input: &Self::Input) -> Option<Self::Output> {
        match (state, input) {
            (State::Idle, Input::Start) => Some(Output::SetAmount),

            (State::WaitingAmount, Input::InputTransactionAmount { .. }) => {
                Some(Output::SelectTransactionMethod {
                    available_methods: vec![TransactionMethod::Emv, TransactionMethod::Pix],
                })
            }

            (
                State::WaitingTransactionMethod { amount },
                Input::SelectTransactionMethod { transaction_method },
            ) => Some(Output::StartProcessing {
                amount: *amount,
                transaction_method: *transaction_method,
            }),

            (State::Processing { .. }, Input::ProcessingError { reason }) => {
                Some(Output::Finished {
                    transaction_status: TransactionStatus::Failure {
                        reason: reason.clone(),
                    },
                })
            }

            (State::Processing { .. }, Input::SuccessfullyProcessed) => Some(Output::Finished {
                transaction_status: TransactionStatus::Success,
            }),

            _ => None,
        }
    }
}
