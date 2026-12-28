pub fn run(topic: Option<&str>) {
    match topic {
        Some("help") | None => println!("This is the help bro"),
        Some(unknown) => {
            eprintln!("Unknown help topic: {unknown}\n");
        }
    }
}
