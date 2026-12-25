use super::*;

#[test]
fn test_parser_ping() {
    assert_eq!(Command::from("PING"), Command::Ping);
    assert_eq!(Command::from("pInG"), Command::Ping);
    assert_eq!(Command::from("PING\r\n"), Command::Ping);
    assert_eq!(Command::from("ping"), Command::Ping);
    assert_eq!(Command::from("PING orders"), Command::InvalidArguments);
}

#[test]
fn test_parser_create() {
    assert_eq!(Command::from("CREATE orders"), Command::Create("orders"));
    assert_eq!(Command::from("create orders"), Command::Create("orders"));
    assert_eq!(Command::from("CREATE\torders"), Command::Create("orders"));
    assert_eq!(Command::from("CREATE"), Command::InvalidArguments);
    assert_eq!(
        Command::from("CREATE orders payments"),
        Command::InvalidArguments
    );
}

#[test]
fn test_parser_exit() {
    assert_eq!(Command::from("EXIT"), Command::Exit);
    assert_eq!(Command::from("exit"), Command::Exit);
    assert_eq!(Command::from("EXIT orders"), Command::InvalidArguments);
}

#[test]
fn test_parser_unknown() {
    assert_eq!(Command::from("HELLO"), Command::Unknown);
    assert_eq!(Command::from(""), Command::Unknown);
}

#[test]
fn test_parser_push() {
    assert_eq!(
        Command::from("PUSH orders hello world"),
        Command::Push("orders", b"hello world")
    );
    assert_eq!(
        Command::from("push orders hello world"),
        Command::Push("orders", b"hello world")
    );
}

#[test]
fn test_parser_push_whitespace() {
    assert_eq!(
        Command::from("PUSH  orders  hello"),
        Command::Push("orders", b"hello")
    );
    assert_eq!(
        Command::from("PUSH orders hello  world"),
        Command::Push("orders", b"hello  world")
    );
    assert_eq!(
        Command::from("PUSH orders hello   "),
        Command::Push("orders", b"hello   ")
    );
    assert_eq!(
        Command::from("PUSH orders hello\r\n"),
        Command::Push("orders", b"hello")
    );
    assert_eq!(
        Command::from("PUSH orders hello\n"),
        Command::Push("orders", b"hello")
    );
    assert_eq!(
        Command::from("PUSH\torders\thello"),
        Command::Push("orders", b"hello")
    );
}

#[test]
fn test_parser_push_invalid_arguments() {
    assert_eq!(Command::from("PUSH"), Command::InvalidArguments);
    assert_eq!(Command::from("PUSH orders"), Command::InvalidArguments);
    assert_eq!(Command::from("PUSH orders\n"), Command::InvalidArguments);
    assert_eq!(Command::from("PUSH orders   "), Command::InvalidArguments);
    assert_eq!(
        Command::from("PUSH orders   \r\n"),
        Command::InvalidArguments
    );
    assert_eq!(Command::from("PUSH orders\t"), Command::InvalidArguments);
}

#[test]
fn test_parser_pop() {
    assert_eq!(Command::from("POP orders"), Command::Pop("orders"));
    assert_eq!(Command::from("pop orders"), Command::Pop("orders"));
    assert_eq!(Command::from("PoP orders"), Command::Pop("orders"));
    assert_eq!(Command::from("POP\torders"), Command::Pop("orders"));
    assert_eq!(Command::from("POP orders\r\n"), Command::Pop("orders"));
    assert_eq!(Command::from("PoP Orders"), Command::Pop("Orders"));
    assert_eq!(Command::from("POP"), Command::InvalidArguments);
    assert_eq!(
        Command::from("POP orders payment"),
        Command::InvalidArguments
    );
}

#[test]
fn test_parser_len() {
    assert_eq!(Command::from("LEN orders"), Command::Len("orders"));
    assert_eq!(Command::from("len orders"), Command::Len("orders"));
    assert_eq!(Command::from("lEn orders"), Command::Len("orders"));
    assert_eq!(Command::from("LEN\torders"), Command::Len("orders"));
    assert_eq!(Command::from("LEN Orders"), Command::Len("Orders"));

    assert_eq!(Command::from("LEN orders\r\n"), Command::Len("orders"));
    assert_eq!(Command::from("LEN"), Command::InvalidArguments);
    assert_eq!(
        Command::from("LEN orders payments"),
        Command::InvalidArguments
    );
}

#[test]
fn test_parser_queues() {
    assert_eq!(Command::from("QUEUES"), Command::Queues);
    assert_eq!(Command::from("queues"), Command::Queues);
    assert_eq!(Command::from("QuEuEs"), Command::Queues);
    assert_eq!(Command::from("QUEUES\r\n"), Command::Queues);
    assert_eq!(Command::from("QUEUES orders"), Command::InvalidArguments);
}

#[test]
fn test_parser_delete() {
    assert_eq!(Command::from("DELETE orders"), Command::Delete("orders"));
    assert_eq!(Command::from("delete orders"), Command::Delete("orders"));
    assert_eq!(Command::from("DeLeTe orders"), Command::Delete("orders"));
    assert_eq!(
        Command::from("DELETE orders\r\n"),
        Command::Delete("orders")
    );
    assert_eq!(Command::from("DELETE"), Command::InvalidArguments);
    assert_eq!(
        Command::from("DELETE orders payments"),
        Command::InvalidArguments
    );
}
