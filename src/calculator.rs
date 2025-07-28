use std::intrinsics::drop_in_place;

///-------------------------------------------------------------------------------
///
/// This is your calculator implementation task
/// to practice enums, structs, and methods.
///
/// Complete the implementation of the Calculator struct and its methods.
///
/// The calculator should support basic arithmetic
/// operations (addition, subtraction, multiplication)
/// with overflow protection and maintain a history
/// of operations.
///
/// Tasks:
/// 1. Implement the OperationType enum methods
/// 2. Implement the Operation struct constructor
/// 3. Implement all Calculator methods
///
///-------------------------------------------------------------------------------

#[derive(Clone)]
pub enum OperationType {
    Addition,
    Subtraction,
    Multiplication,
}

impl OperationType {
    // TODO: Return the string representation of the operation sign
    // Addition -> "+", Subtraction -> "-", Multiplication -> "*"
    pub fn get_sign(&self) -> &str {
        match &self {
            OperationType::Addition => return "+",
            OperationType::Multiplication => {
                return "*";
            }
            OperationType::Subtraction => {
                return "-";
            }
        }
    }

    // TODO: Perform the operation on two i64 numbers with overflow protection
    // Return Some(result) on success, None on overflow
    //
    // Example: OperationType::Multiplication.perform(x, y)
    pub fn perform(&self, x: i64, y: i64) -> Option<i64> {
        let mut calculator = Calculator::new();

        match &self {
            OperationType::Addition => {
                return Calculator::addition(&mut calculator, x, y);
            }
            OperationType::Subtraction => {
                return Calculator::subtraction(&mut calculator, x, y);
            }
            OperationType::Multiplication => {
                return Calculator::multiplication(&mut calculator, x, y);
            }
        }
    }
}

#[derive(Clone)]
pub struct Operation {
    pub first_num: i64,
    pub second_num: i64,
    pub operation_type: OperationType,
}

impl Operation {
    // TODO: Create a new Operation with the given parameters
    pub fn new(first_num: i64, second_num: i64, operation_type: OperationType) -> Self {
        return Operation {
            first_num: first_num,
            second_num: second_num,
            operation_type: operation_type,
        };
    }
}

pub struct Calculator {
    pub history: Vec<Operation>,
}

impl Calculator {
    // TODO: Create a new Calculator with empty history
    pub fn new() -> Self {
        let v = Vec::new();
        return Calculator { history: v };
    }

    // TODO: Perform addition and store successful operations in history
    // Return Some(result) on success, None on overflow
    pub fn addition(&mut self, x: i64, y: i64) -> Option<i64> {



        let r = x.checked_add(y);

        self.history.push(Operation { first_num: x , second_num: y , operation_type: OperationType::Addition });

        return r;
    }

    // TODO: Perform subtraction and store successful operations in history
    // Return Some(result) on success, None on overflow
    pub fn subtraction(&mut self, x: i64, y: i64) -> Option<i64> {
        let r = x.checked_sub(y);
        self.history.push(Operation { first_num: x , second_num: y , operation_type: OperationType::Subtraction });

        return r;
    }

    // TODO: Perform multiplication and store successful operations in history
    // Return Some(result) on success, None on overflow
    pub fn multiplication(&mut self, x: i64, y: i64) -> Option<i64> {
        let r = x.checked_mul(y);
        self.history.push(Operation { first_num: x , second_num: y , operation_type: OperationType::Multiplication });

        return r;
    }

    // TODO: Generate a formatted string showing all operations in history
    // Format: "index: first_num operation_sign second_num = result\n"
    //
    // Example: "0: 5 + 3 = 8\n1: 10 - 2 = 8\n"
    pub fn show_history(&self) -> String {
        let data = &self.history;

        let mut add = 0;
        let mut a: String = String::from("");

        for i in data {
            match i.operation_type {
                OperationType::Addition => {
                    let value = i.first_num + i.second_num;
                    let data = format!("{}: {} + {} = {}\n", add, i.first_num, i.second_num, value);
                    a.push_str(&data);
                }
                OperationType::Subtraction => {
                    let value = i.first_num - i.second_num;
                    let data = format!("{}: {} - {} = {}\n", add, i.first_num, i.second_num, value);
                    a.push_str(&data);
                }
                OperationType::Multiplication => {
                    let value = i.first_num * i.second_num;
                    let data = format!("{}: {} * {} = {}\n", add, i.first_num, i.second_num, value);
                    a.push_str(&data)
                }
            }
            add += 1;
        }
        return a;
    }

    // TODO: Repeat an operation from history by index
    // Add the repeated operation to history and return the result
    // Return None if the index is invalid
    pub fn repeat(&mut self, operation_index: usize) -> Option<i64> {
        let exsists = self.history.get(operation_index);

        match exsists {
            Some(data) => match data.operation_type {
                OperationType::Addition => {
                    let r = data.first_num + data.second_num;
                    self.history.push(Operation { first_num: data.first_num, second_num: data.second_num, operation_type: OperationType::Addition });

                    return Some(r);
                }
                OperationType::Subtraction => {
                    let r = data.first_num - data.second_num;
                    self.history.push(Operation { first_num: data.first_num, second_num: data.second_num, operation_type: OperationType::Subtraction });

                    return Some(r);
                }
                OperationType::Multiplication => {
                    let r = data.first_num * data.second_num;

                    self.history.push(Operation { first_num: data.first_num, second_num: data.second_num, operation_type: OperationType::Multiplication });

                    return Some(r);
                }
            },
            None => {
                return None;
            }
        }
    }

    // TODO: Clear all operations from history
    pub fn clear_history(&mut self) {
        self.history.clear();
    }
}
