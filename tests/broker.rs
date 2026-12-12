use rust_broker_lab::Broker;

#[test]
fn messages_are_received_once_in_publication_order() {
    let mut broker = Broker::new();

    assert_eq!(broker.receive(), None);

    let first = String::from("注文を受け付けた");
    let second = String::from("在庫を確保した");
    broker.publish(first);
    broker.publish(second);

    let received = broker.receive().expect("最初のメッセージがある");
    assert_eq!(received.1, "注文を受け付けた");

    broker.publish(String::from("発送を依頼した"));
    assert_eq!(broker.receive().unwrap().1, "在庫を確保した");
    assert_eq!(broker.receive().unwrap().1, "発送を依頼した");
    assert_eq!(broker.receive(), None);

    broker.publish(String::from("配達が完了した"));
    assert_eq!(broker.receive().unwrap().1, "配達が完了した");
    assert_eq!(broker.receive(), None);
}

#[test]
fn messages_are_peek_once_in_publication_order() {
    let mut broker = Broker::new();

    assert_eq!(broker.peek(), None);

    let first = String::from("注文を受け付けた");
    let second = String::from("在庫を確保した");
    broker.publish(first);
    broker.publish(second);

    assert_eq!(broker.peek(), Some(&String::from("注文を受け付けた")));
    assert_eq!(broker.peek(), Some(&String::from("注文を受け付けた")));

    assert_eq!(broker.receive().unwrap().1, "注文を受け付けた");
    assert_eq!(broker.peek(), Some(&String::from("在庫を確保した")));

    assert_eq!(broker.receive().unwrap().1, "在庫を確保した");
    assert_eq!(broker.peek(), None);
}

#[test]
fn acknowledged_delivery_cannot_be_requeued() {
    let mut broker = Broker::new();

    broker.publish(String::from("A"));
    let received = broker.receive();

    assert_eq!(broker.receive(), None);
    assert_eq!(broker.peek(), None);

    assert_eq!(broker.ack(received.unwrap().0), Ok(()));

    assert_eq!(broker.receive(), None);
    assert_eq!(broker.peek(), None);
}

#[test]
fn nacked_message_is_redelivered_after_waiting_messages() {
    let mut broker = Broker::new();

    broker.publish(String::from("A"));
    broker.publish(String::from("B"));

    let received_a = broker.receive().unwrap();

    assert_eq!(broker.nack(received_a.0), Ok(()));

    let received_b = broker.receive().unwrap();
    let received_a_after_nack = broker.receive().unwrap();

    assert_eq!(received_b.1, "B");
    assert_eq!(received_a_after_nack.1, "A");

    assert_ne!(received_a.0, received_a_after_nack.0);
}

#[test]
fn invalid_delivery_id_leaves_broker_state_unchanged() {
    let mut broker = Broker::new();

    broker.publish(String::from("A"));
    broker.publish(String::from("B"));
    let received_a = broker.receive().unwrap();
    let received_b = broker.receive().unwrap();

    broker.publish(String::from("C"));
    broker.publish(String::from("D"));

    let unknown_id = 999 as u64;
    assert!(broker.ack(unknown_id).is_err());
    assert!(broker.nack(unknown_id).is_err());

    assert!(broker.ack(received_a.0).is_ok());
    assert!(broker.nack(received_b.0).is_ok());

    assert!(broker.ack(received_a.0).is_err());
    assert!(broker.nack(received_b.0).is_err());

    assert_eq!(broker.receive().unwrap().1, "C");
    assert_eq!(broker.receive().unwrap().1, "D");
}
