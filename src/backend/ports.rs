use std::{sync::Arc, time::Duration};

use tokio::{net::TcpStream, sync::Semaphore, time::timeout};

pub async fn find_ports() {
    let ip = "127.0.0.1";
    let semaphores = Arc::new(Semaphore::new(500));
    let mut handles= Vec::new();

    for port in 1..1024 {
        let permit = semaphores.clone().acquire_owned().await.unwrap();
        let addr = format!("{}:{}", ip, port);

        handles.push(tokio::spawn(async move {
            let is_open = matches!(
                timeout(Duration::from_millis(300), TcpStream::connect(&addr)).await,
                Ok(Ok(_))
            );

            drop(permit);

            if is_open {
                println!("Port {} is open", port);
            }
        }));
    }

    for handle in handles {
        let _ = handle.await;
    }
}