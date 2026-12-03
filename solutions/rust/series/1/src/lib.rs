pub fn series(digits: &str, len: usize) -> Vec<String>{
    let mut vec:Vec<char> = digits.chars().collect();
    let mut end:Vec<String> = vec![];
    while len > 0 && len <= vec.len(){
        // end.push(vec[0..len].to_vec());
        let str: String = vec[0..len].iter().copied().collect();
        end.push(str);
        vec.drain(0..1).for_each(drop);
    }
    end
}