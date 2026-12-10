/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:27.695621
+ Revised: 	2026/12/10 12:52:41.426483
*/

use std::sync::mpsc;

use super::*;

fn first(lock: &Path) -> Instance {
    match Instance::acquire(lock).unwrap() {
        Start::First(instance) => instance,
        Start::Another => panic!("the lock was taken"),
    }
}

fn is_another(lock: &Path) -> bool {
    matches!(Instance::acquire(lock).unwrap(), Start::Another)
}

#[test]
fn a_second_launch_shows_the_first_and_the_lock_frees_on_exit() {
    let folder = tempfile::tempdir().unwrap();
    let lock = folder.path().join("made").join("app.lock");
    let (shown, shows) = mpsc::channel();
    let listener = first(&lock).listen(move || shown.send(()).unwrap()).unwrap();
    assert!(is_another(&lock));
    ask_to_show(&lock).unwrap();
    shows.recv_timeout(Duration::from_secs(5)).unwrap();
    drop(listener);
    assert!(!port_file(&lock).exists());
    assert!(!is_another(&lock));
}

#[test]
fn a_failing_show_and_a_stranger_do_not_end_the_listener() {
    let folder = tempfile::tempdir().unwrap();
    let lock = folder.path().join("app.lock");
    let (asked, asks) = mpsc::channel();
    let _listener = first(&lock)
        .listen(move || {
            asked.send(()).unwrap();
            panic!("no window");
        })
        .unwrap();
    let port: u16 = std::fs::read_to_string(port_file(&lock)).unwrap().parse().unwrap();
    TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap().write_all(b"quit\n").unwrap();
    for _ in 0..2 {
        ask_to_show(&lock).unwrap();
        asks.recv_timeout(Duration::from_secs(5)).unwrap();
    }
    assert!(asks.try_recv().is_err(), "the stranger's message counted as a show");
}

#[test]
fn a_port_file_of_another_copy_is_left_alone() {
    let folder = tempfile::tempdir().unwrap();
    let lock = folder.path().join("app.lock");
    let listener = first(&lock).listen(|| {}).unwrap();
    std::fs::write(port_file(&lock), "1").unwrap();
    drop(listener);
    assert_eq!(std::fs::read_to_string(port_file(&lock)).unwrap(), "1");
}

#[test]
fn a_stale_or_damaged_port_file_is_an_error_not_a_hang() {
    let folder = tempfile::tempdir().unwrap();
    let lock = folder.path().join("app.lock");
    assert!(ask_to_show(&lock).is_err());
    std::fs::write(port_file(&lock), "not a port").unwrap();
    assert_eq!(ask_to_show(&lock).unwrap_err().kind(), io::ErrorKind::InvalidData);
    let unused = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    std::fs::write(port_file(&lock), unused.to_string()).unwrap();
    assert!(ask_to_show(&lock).is_err());
}

#[test]
fn a_crashed_copys_port_file_is_cleared_when_the_lock_is_taken() {
    let folder = tempfile::tempdir().unwrap();
    let lock = folder.path().join("app.lock");
    std::fs::write(port_file(&lock), "40404").unwrap();
    let _instance = first(&lock);
    assert!(!port_file(&lock).exists());
}
