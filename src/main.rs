use serialport::SerialPort;
use std::env;
use std::thread;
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
const INIT_SEQUENCE_3: [u8; 12] = [
    0x08, 0x00, 0x00, 0x00, 0x01, 0x05, 0x02, 0x00, 0x14, 0x00, 0x00, 0x00,
];
const INIT_SEQUENCE_4: [u8; 12] = [
    0x08, 0x00, 0x00, 0x00, 0x01, 0x05, 0x03, 0x00, 0x13, 0x00, 0x00, 0x00,
];
const INIT_SEQUENCE_5: [u8; 12] = [
    0x08, 0x00, 0x00, 0x00, 0x01, 0x05, 0x04, 0x00, 0x01, 0x00, 0x00, 0x00,
];
const INIT_SEQUENCE_6: [u8; 12] = [
    0x08, 0x00, 0x00, 0x00, 0x01, 0x05, 0x05, 0x00, 0x06, 0x00, 0x00, 0x00,
];
const INIT_SEQUENCE_7: [u8; 12] = [
    0x08, 0x00, 0x00, 0x00, 0x01, 0x05, 0x06, 0x00, 0x04, 0x00, 0x00, 0x00,
];
const INIT_SEQUENCE_8: [u8; 12] = [
    0x08, 0x00, 0x00, 0x00, 0x01, 0x05, 0x07, 0x00, 0x02, 0x00, 0x00, 0x00,
];
const INIT_SEQUENCE_9: [u8; 12] = [
    0x08, 0x00, 0x00, 0x00, 0x01, 0x05, 0x08, 0x00, 0x03, 0x00, 0x00, 0x00,
];
const INIT_SEQUENCE_10: [u8; 12] = [
    0x08, 0x00, 0x00, 0x00, 0x01, 0x05, 0x09, 0x00, 0x07, 0x00, 0x00, 0x00,
];
const INIT_SEQUENCE_11: [u8; 8] = [0x04, 0x00, 0x00, 0x00, 0x01, 0x0f, 0x0a, 0x00];

fn write_and_validate(port: &mut Box<dyn SerialPort>, data: &[u8]) {
    let mut serial_buf: Vec<u8> = vec![0; 128];

    let payload = frame_payload(data);
    print_payload(&payload);

    thread::sleep(Duration::from_millis(10));

    port.write_all(&payload).expect("write failed");

    let bytes_read = port.read(serial_buf.as_mut_slice()).unwrap();
    let payload = &serial_buf[0..bytes_read];
    print_payload(payload);

    assert!(validate_ack(payload), "invalid payload");
}

fn initialize(port: &mut Box<dyn SerialPort>) {
    write_and_validate(port, &INIT_SEQUENCE_1);
    write_and_validate(port, &INIT_SEQUENCE_2);
    write_and_validate(port, &INIT_SEQUENCE_3);
    write_and_validate(port, &INIT_SEQUENCE_4);
    write_and_validate(port, &INIT_SEQUENCE_5);
    write_and_validate(port, &INIT_SEQUENCE_6);
    write_and_validate(port, &INIT_SEQUENCE_7);
    write_and_validate(port, &INIT_SEQUENCE_8);
    write_and_validate(port, &INIT_SEQUENCE_9);
    write_and_validate(port, &INIT_SEQUENCE_10);
    write_and_validate(port, &INIT_SEQUENCE_11);
}

fn change_sample_rate(port: &mut Box<dyn SerialPort>, sample_rate_hz: u32) {
    const SAMPLE_RATE_HEADER: [u8; 8] = [0x08, 0x00, 0x00, 0x00, 0x01, 0x09, 0x0b, 0x00];

    let mut packet: [u8; 12] = [0; 12];
    packet[0..SAMPLE_RATE_HEADER.len()].copy_from_slice(&SAMPLE_RATE_HEADER);

    let rate_bytes = sample_rate_hz.to_le_bytes();
    packet[8] = rate_bytes[0];
    packet[9] = rate_bytes[1];
    packet[10] = rate_bytes[2];

    write_and_validate(port, &packet);
}

fn is_valid_rate(rate: u32) -> bool {
    const VALID_SAMPLE_RATES: &[u32] = &[1, 2, 5, 10, 25, 50, 100, 200, 500, 1000, 2000, 5000];
    VALID_SAMPLE_RATES.contains(&rate)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sample_rate = 10;

    if args.len() == 2 {
        let number_arg = &args[1];
        sample_rate = match number_arg.parse() {
            Ok(num) => num,
            Err(_) => {
                eprintln!(
                    "Error: sample rate needs to be a positive number: '{}'.",
                    number_arg
                );
                return;
            }
        }
    }

    if !is_valid_rate(sample_rate) {
        eprintln!("Error: {} Hz is not a valid sample rate.", sample_rate);
        eprintln!("Usage: {} <sample_rate>", args[0]);
        return;
    }

    let port_name = "/dev/ttyACM0";
    let baud_rate = 115200;

    let mut port: Box<dyn SerialPort> = serialport::new(port_name, baud_rate)
        .timeout(Duration::from_millis(10))
        .open()
        .expect("failed to open port");

    initialize(&mut port);
    change_sample_rate(&mut port, 200)
}

fn is_debug_enabled() -> bool {
    match env::var("PRINT_PAYLOAD") {
        Ok(val) => val == "1" || val.to_lowercase() == "true",
        Err(_) => false,
    }
}

fn print_payload(payload: &[u8]) {
    if is_debug_enabled() {
        for x in payload {
            print!("0x{:02x}, ", x);
        }
        println!("");
    }
}
