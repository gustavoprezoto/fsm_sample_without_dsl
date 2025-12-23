mod domain;
mod fsm;

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use crate::fsm::transactional::transaction::Input::{InputTransactionAmount, ProcessingError, SelectTransactionMethod, Start, SuccessfullyProcessed};
    use crate::fsm::transactional::transaction::State::Idle;
    use crate::fsm::transactional::transaction::TransactionFsm;
    use crate::fsm::transactional::transaction::TransactionMethod::Emv;
    use rust_fsm::StateMachine;

    #[test]
    fn generic_test() {
        let mut transaction_fsm: StateMachine<TransactionFsm> = StateMachine::new();

        assert_eq!(transaction_fsm.state(), &Idle);
        println!("Estado atual: {:?}", transaction_fsm.state());

        let _ = transaction_fsm.consume(&Start);
        println!("Estado atual: {:?}", transaction_fsm.state());

        let _ = transaction_fsm.consume(&InputTransactionAmount { amount: 1000 });
        println!("Estado atual: {:?}", transaction_fsm.state());

        let _ = transaction_fsm.consume(&SelectTransactionMethod {
            transaction_method: Emv,
        });
        println!("Estado atual: {:?}", transaction_fsm.state());

        let _ = transaction_fsm.consume(&SuccessfullyProcessed);
        println!("Estado atual: {:?}", transaction_fsm.state());
    }

    #[test]
    fn test_initial_state() {
        let transaction_fsm: StateMachine<TransactionFsm> = StateMachine::new();
        assert_eq!(transaction_fsm.state(), &Idle);
    }

    #[test]
    fn test_outputs() {
        let mut transaction_fsm: StateMachine<TransactionFsm> = StateMachine::new();

        assert_eq!(transaction_fsm.state(), &Idle);
        let _ = transaction_fsm.consume(&Start);
        let _ = transaction_fsm.consume(&InputTransactionAmount { amount: 1000 });

        let output = transaction_fsm
            .consume(&SelectTransactionMethod {
                transaction_method: Emv,
            })
            .unwrap()
            .unwrap();
        println!("Output: {:?}", output)
    }

    #[test]
    fn test_output_failed_processing() {
        let mut transaction_fsm: StateMachine<TransactionFsm> = StateMachine::new();

        assert_eq!(transaction_fsm.state(), &Idle);
        println!("Estado atual: {:?}", transaction_fsm.state());

        let _ = transaction_fsm.consume(&Start);
        println!("Estado atual: {:?}", transaction_fsm.state());

        let _ = transaction_fsm.consume(&InputTransactionAmount { amount: 1000 });
        println!("Estado atual: {:?}", transaction_fsm.state());

        let _ = transaction_fsm.consume(&SelectTransactionMethod {
            transaction_method: Emv,
        });
        println!("Estado atual: {:?}", transaction_fsm.state());

        let output = transaction_fsm.consume(&ProcessingError {reason: String::from("Saldo insuficiente")}).unwrap().unwrap();
        println!("Output: {:?}", output);
        println!("Estado atual: {:?}", transaction_fsm.state());
    }
}
