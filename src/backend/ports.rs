use std::{sync::{Arc}, time::Duration};

use tokio::{net::TcpStream, sync::Semaphore, time::timeout, sync::Mutex};

pub async fn find_ports() -> Vec<i32> {
    let ip = "127.0.0.1";
    let semaphores = Arc::new(Semaphore::new(500));
    let mut handles= Vec::new();
    let shared_open_ports = Arc::new(Mutex::new(Vec::new()));

    for port in 1..65535 {
        let open_ports_clone = Arc::clone(&shared_open_ports);
        let permit = semaphores.clone().acquire_owned().await.unwrap();
        let addr = format!("{}:{}", ip, port);

        handles.push(tokio::spawn(async move {
            let mut open_ports = open_ports_clone.lock().await;
            let is_open = matches!(
                timeout(Duration::from_millis(300), TcpStream::connect(&addr)).await,
                Ok(Ok(_))
            );

            drop(permit);

            if is_open {
                open_ports.push(port);
            }
        }));
    }

    for handle in handles {
        let _ = handle.await;
    };

    shared_open_ports.lock().await.to_owned()
}