use std::{collections::HashMap};

pub fn brackets_are_balanced(string: &str) -> bool {
    let brack_types = HashMap::from
    ([('{', '}'), ('(', ')'), ('[', ']')]);

    let mut stack:Vec<char> = vec![];
    for letter in string.chars(){
        if let Some(&a) = brack_types.get(&letter) {
            stack.push(a);
        }
        else if ")}]".contains(letter){
            if stack.pop() != Some(letter){
                return false;
            }
        }
    }
    stack.is_empty()


    
}
