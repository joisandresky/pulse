use super::*;

#[test]
fn test_create_queue() {
    let mut broker = Broker::new();
    assert_eq!(broker.create_queue("orders"), Ok(()));
    assert!(broker.queues.contains_key("orders"));
}

#[test]
fn test_new_queue_is_empty() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();

    assert!(broker.queues.get("orders").unwrap().is_empty());
}

#[test]
fn test_create_multiple_queue() {
    let mut broker = Broker::new();
    assert_eq!(broker.create_queue("orders"), Ok(()));
    assert_eq!(broker.create_queue("payments"), Ok(()));
    assert_eq!(broker.queues.len(), 2);
    assert!(broker.queues.contains_key("orders"));
    assert!(broker.queues.contains_key("payments"));
}

#[test]
fn test_duplicate_create_queue() {
    let mut broker = Broker::new();
    assert_eq!(broker.create_queue("orders"), Ok(()));
    assert!(broker.queues.contains_key("orders"));
    assert_eq!(
        broker.create_queue("orders"),
        Err(BrokerError::QueueAlreadyExist)
    );
}

#[test]
fn test_push_message() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();

    broker.push("orders", b"order-001").unwrap();

    let queue = broker.queues.get("orders").unwrap();
    assert_eq!(queue.len(), 1);
    assert_eq!(queue.front().unwrap(), b"order-001");
}

#[test]
fn test_push_queue_not_found() {
    let mut broker = Broker::new();
    assert_eq!(
        broker.push("orders", b"order-001"),
        Err(BrokerError::QueueNotFound)
    );
    assert!(broker.queues.is_empty());
}

#[test]
fn test_push_multiple_messages() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();

    broker.push("orders", b"order-001").unwrap();
    broker.push("orders", b"order-002").unwrap();
    broker.push("orders", b"order-003").unwrap();

    let queue = broker.queues.get("orders").unwrap();

    assert_eq!(queue.len(), 3);
    assert_eq!(queue[0], b"order-001");
    assert_eq!(queue[1], b"order-002");
    assert_eq!(queue[2], b"order-003");
}

#[test]
fn test_push_queue_isolation() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();
    broker.create_queue("payments").unwrap();

    broker.push("orders", b"order-001").unwrap();

    let order_queue = broker.queues.get("orders").unwrap();
    let payment_queue = broker.queues.get("payments").unwrap();

    assert_eq!(order_queue.len(), 1);
    assert!(payment_queue.is_empty());
}

#[test]
fn test_push_message_ownership() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();

    {
        let message = String::from("order-001");

        broker.push("orders", message.as_bytes()).unwrap();
    }

    let queue = broker.queues.get("orders").unwrap();
    assert_eq!(queue.len(), 1);
    assert_eq!(queue[0], b"order-001");
}

#[test]
fn test_pop_message() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();

    broker.push("orders", b"order-001").unwrap();

    assert_eq!(broker.pop("orders"), Ok(Some(b"order-001".to_vec())));
    let queue = broker.queues.get("orders").unwrap();
    assert!(queue.is_empty());
}

#[test]
fn test_pop_empty_queue() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();

    assert_eq!(broker.pop("orders"), Ok(None));
}

#[test]
fn test_pop_queue_not_found() {
    let mut broker = Broker::new();

    assert_eq!(broker.pop("orders"), Err(BrokerError::QueueNotFound));
}

#[test]
fn test_pop_fifo() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();

    broker.push("orders", b"order-001").unwrap();
    broker.push("orders", b"order-002").unwrap();
    broker.push("orders", b"order-003").unwrap();

    assert_eq!(broker.pop("orders"), Ok(Some(b"order-001".to_vec())));
    assert_eq!(broker.pop("orders"), Ok(Some(b"order-002".to_vec())));
    assert_eq!(broker.pop("orders"), Ok(Some(b"order-003".to_vec())));
    assert_eq!(broker.pop("orders"), Ok(None));
}

#[test]
fn test_pop_queue_isolation() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();
    broker.create_queue("payments").unwrap();

    broker.push("orders", b"order-001").unwrap();
    broker.push("payments", b"payments-001").unwrap();

    assert_eq!(broker.pop("orders"), Ok(Some(b"order-001".to_vec())));
    assert_eq!(broker.pop("orders"), Ok(None));
    assert_eq!(broker.pop("payments"), Ok(Some(b"payments-001".to_vec())));
    assert_eq!(broker.pop("payments"), Ok(None));
}

#[test]
fn test_len_empty_queue() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();

    assert_eq!(broker.len("orders"), Ok(0));
}

#[test]
fn test_len_queue_not_found() {
    let broker = Broker::new();

    assert_eq!(broker.len("orders"), Err(BrokerError::QueueNotFound));
}

#[test]
fn test_len_after_push() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();

    broker.push("orders", b"hello").unwrap();
    broker.push("orders", b"world").unwrap();
    broker.push("orders", b"rust").unwrap();

    assert_eq!(broker.len("orders"), Ok(3));
}

#[test]
fn test_len_after_pop() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();

    broker.push("orders", b"hello").unwrap();
    broker.push("orders", b"world").unwrap();

    broker.pop("orders").unwrap();

    assert_eq!(broker.len("orders"), Ok(1));
}

#[test]
fn test_len_queue_isolation() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();
    broker.create_queue("payments").unwrap();

    broker.push("orders", b"hello").unwrap();
    broker.push("orders", b"world").unwrap();

    broker.pop("orders").unwrap();

    assert_eq!(broker.len("orders"), Ok(1));
    assert_eq!(broker.len("payments"), Ok(0));
}

#[test]
fn test_queues_empty() {
    let broker = Broker::new();

    assert_eq!(broker.queues().next(), None);
}

#[test]
fn test_queues_single() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();

    let mut queues = broker.queues();
    assert_eq!(queues.next(), Some("orders"));
    assert_eq!(queues.next(), None);
}

#[test]
fn test_queues_multiple() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();
    broker.create_queue("payments").unwrap();

    let mut queues: Vec<&str> = broker.queues().collect();

    queues.sort_unstable();

    assert_eq!(queues, vec!["orders", "payments"]);
}

#[test]
fn test_queues_after_push_and_pop() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();
    broker.create_queue("payments").unwrap();

    let mut queues: Vec<&str> = broker.queues().collect();
    queues.sort_unstable();

    assert_eq!(queues, vec!["orders", "payments"]);

    broker.push("orders", b"hello").unwrap();
    broker.push("payments", b"world").unwrap();

    let mut queues: Vec<&str> = broker.queues().collect();
    queues.sort_unstable();

    assert_eq!(queues, vec!["orders", "payments"]);

    broker.pop("orders").unwrap();
    broker.pop("payments").unwrap();

    let mut queues: Vec<&str> = broker.queues().collect();
    queues.sort_unstable();

    assert_eq!(queues, vec!["orders", "payments"])
}

#[test]
fn test_delete_queue() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();

    assert_eq!(broker.delete_queue("orders"), Ok(()));
    assert!(!broker.queues.contains_key("orders"));
    assert_eq!(broker.len("orders"), Err(BrokerError::QueueNotFound));
}

#[test]
fn test_delete_queue_clears_message() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();

    broker.push("orders", b"hello").unwrap();

    let len = broker.len("orders").unwrap();
    assert_eq!(len, 1);

    assert_eq!(broker.delete_queue("orders"), Ok(()));

    broker.create_queue("orders").unwrap();

    assert_eq!(broker.pop("orders"), Ok(None));
}

#[test]
fn test_delete_queue_not_found() {
    let mut broker = Broker::new();

    assert_eq!(
        broker.delete_queue("orders"),
        Err(BrokerError::QueueNotFound)
    );
}

#[test]
fn test_delete_queue_isolation() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();
    broker.create_queue("payments").unwrap();

    broker.push("orders", b"hello").unwrap();
    broker.push("orders", b"world").unwrap();

    broker.push("payments", b"payment-world").unwrap();

    broker.delete_queue("orders").unwrap();

    let queues: Vec<&str> = broker.queues().collect();

    assert_eq!(queues, vec!["payments"]);
    assert_eq!(broker.pop("payments"), Ok(Some(b"payment-world".to_vec())));
    assert_eq!(broker.len("orders"), Err(BrokerError::QueueNotFound));
}

#[test]
fn test_push_message_at_max_size() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();

    let payload = vec![b'a'; MAX_MESSAGE_SIZE];

    assert_eq!(broker.push("orders", &payload), Ok(()));
    assert_eq!(broker.len("orders"), Ok(1));
}

#[test]
fn test_push_message_too_large() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();

    let payload = vec![b'a'; MAX_MESSAGE_SIZE + 1];

    assert_eq!(
        broker.push("orders", &payload),
        Err(BrokerError::MessageTooLarge)
    );
    assert_eq!(broker.len("orders"), Ok(0));
}

#[test]
fn test_push_message_too_large_preserves_existing_messages() {
    let mut broker = Broker::new();
    broker.create_queue("orders").unwrap();

    broker.push("orders", b"hello").unwrap();
    let payload = vec![b'a'; MAX_MESSAGE_SIZE + 1];

    assert_eq!(
        broker.push("orders", &payload),
        Err(BrokerError::MessageTooLarge)
    );
    assert_eq!(broker.len("orders"), Ok(1));
    assert_eq!(broker.pop("orders"), Ok(Some(b"hello".to_vec())));
}

#[test]
fn test_push_message_too_large_not_found() {
    let mut broker = Broker::new();

    let payload = vec![b'a'; MAX_MESSAGE_SIZE + 1];
    assert_eq!(
        broker.push("orders", &payload),
        Err(BrokerError::QueueNotFound)
    );
}
