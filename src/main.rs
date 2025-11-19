use serialport::SerialPort;
use std::time::Duration;

const START_FRAME: u8 = 0xA5;
const END_FRAME: u8 = 0x5A;

fn compute_checksum(payload: &[u8]) -> u8 {
    payload[1..].iter().fold(0u8, |acc, &b| acc ^ b)
}

fn validate_checksum(payload: &[u8], checksum: u8) -> bool {
    compute_checksum(payload) == checksum
}

fn frame_payload(data: &[u8]) -> Vec<u8> {
    let checksum = compute_checksum(data);

    let len = 1 + data.len() + 2;
    let mut payload = Vec::with_capacity(len);

    payload.push(START_FRAME);
    payload.extend_from_slice(data);
    payload.push(checksum);
    payload.push(END_FRAME);

    payload
}

fn deframe_payload(payload: &[u8]) -> &[u8] {
    let len = payload.len();

    assert!(
        *payload.first().unwrap() == START_FRAME,
        "invalid start framing"
    );
    assert!(*payload.last().unwrap() == END_FRAME, "invalid end framing");

    &payload[1..len - 1]
}

fn validate_ack(payload: &[u8]) -> bool {
    const ACK_PACKET: u8 = 0x80;
    let data = deframe_payload(payload);
    let checksum = data.last().unwrap();

    validate_checksum(&data[..data.len() - 1], *checksum) && data[7] == ACK_PACKET
}

const INIT_SEQUENCE_1: [u8; 8] = [0x04, 0x00, 0x00, 0x00, 0x01, 0x07, 0x00, 0x00];
const INIT_SEQUENCE_2: [u8; 8] = [0x04, 0x00, 0x00, 0x00, 0x01, 0x08, 0x01, 0x00];

fn write_and_validate(port: &mut Box<dyn SerialPort>, data: &[u8]) {
    let mut serial_buf: Vec<u8> = vec![0; 128];

    let payload = frame_payload(data);
    for x in &payload {
        print!("0x{:02x}, ", x);
    }
    println!("");

    port.write_all(&payload).expect("write failed");

    let bytes_read = port.read(serial_buf.as_mut_slice()).unwrap();
    let payload = &serial_buf[0..bytes_read];
    for x in payload {
        print!("0x{:02x}, ", x);
    }
    println!("");

    assert!(validate_ack(payload), "invalid payload");
}

fn initialize(port: &mut Box<dyn SerialPort>) {
    write_and_validate(port, &INIT_SEQUENCE_1);
    write_and_validate(port, &INIT_SEQUENCE_2);
}

fn main() {
    let port_name = "/dev/ttyACM0";
    let baud_rate = 115200;

    let mut port: Box<dyn SerialPort> = serialport::new(port_name, baud_rate)
        .timeout(Duration::from_millis(10))
        .open()
        .expect("failed to open port");

    initialize(&mut port);
}
