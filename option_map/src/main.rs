fn main() {
    let some_value = Some("Olá");
    let res = some_value.map(|s| format!("*** {} ***", s));
    println!("res: {:?}", res);

    let none_value: Option<&str> = None;
    let res = none_value.map(|s| format!("*** {} ***", s));
    println!("res: {:?}", res);
}
