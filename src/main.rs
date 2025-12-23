use crate::fsm::transactional::transaction::State::Idle;
use crate::fsm::transactional::transaction::TransactionFsm;
use rust_fsm::StateMachine;
use crate::fsm::transactional::transaction::Input::{InputTransactionAmount, SelectTransactionMethod, Start, SuccessfullyProcessed};
use crate::fsm::transactional::transaction::TransactionMethod::Emv;

mod domain;
mod fsm;

fn main() {
    let mut transaction_fsm: StateMachine<TransactionFsm> = StateMachine::new();

    assert_eq!(transaction_fsm.state(), &Idle);
    println!("Estado atual: {:?}", transaction_fsm.state());

    let _ =transaction_fsm.consume(&Start);
    println!("Estado atual: {:?}", transaction_fsm.state());

    let _ =transaction_fsm.consume(&InputTransactionAmount { amount: 1000 });
    println!("Estado atual: {:?}", transaction_fsm.state());

    let _ =transaction_fsm.consume(&SelectTransactionMethod { transaction_method: Emv });
    println!("Estado atual: {:?}", transaction_fsm.state());

    let _ =transaction_fsm.consume(&SuccessfullyProcessed);
    println!("Estado atual: {:?}", transaction_fsm.state());
}

#[cfg(test)]
mod tests {
    use rust_fsm::StateMachine;
    use crate::fsm::transactional::transaction::Input::{InputTransactionAmount, SelectTransactionMethod, Start, SuccessfullyProcessed};
    use crate::fsm::transactional::transaction::State::Idle;
    use crate::fsm::transactional::transaction::TransactionFsm;
    use crate::fsm::transactional::transaction::TransactionMethod::Emv;

    #[test]
    fn test_initial_state() {
        let transaction_fsm: StateMachine<TransactionFsm> = StateMachine::new();
        assert_eq!(transaction_fsm.state(), &Idle);
    }

    #[test]
    fn test_outputs() {
        let mut transaction_fsm: StateMachine<TransactionFsm> = StateMachine::new();

        assert_eq!(transaction_fsm.state(), &Idle);
        let _ =transaction_fsm.consume(&Start);
        let _ =transaction_fsm.consume(&InputTransactionAmount { amount: 1000 });

        let output =transaction_fsm.consume(&SelectTransactionMethod { transaction_method: Emv }).unwrap().unwrap();
        println!("Output: {:?}", output)
    }
}