//! red-async · red asíncrona con pool de conexiones y carga medida.
//!
//! Qué hace:
//!   · arranca un servidor HTTP mínimo en el propio teléfono (127.0.0.1, sin salir a internet);
//!   · lanza N peticiones concurrentes con un pool de conexiones reutilizables;
//!   · mide latencia (p50/p95/máx), throughput y errores.
//! Qué no hace: no apunta a servidores ajenos (una carga de 10.000 peticiones a un tercero
//!   sería abusiva); solo a localhost.
//!
//! Uso: red-async [N] [concurrencia]

use std::collections::BTreeMap;
use std::io;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Mutex, Semaphore};

/// Servidor mínimo: responde 200 a cualquier petición, con un pequeño trabajo simulado.
pub async fn servidor(listener: TcpListener) {
    loop {
        let Ok((mut socket, _)) = listener.accept().await else { return };
        tokio::spawn(async move {
            let mut buf = [0u8; 1024];
            loop {
                match socket.read(&mut buf).await {
                    Ok(0) | Err(_) => return,
                    Ok(_) => {}
                }
                tokio::time::sleep(Duration::from_millis(2)).await; // trabajo simulado
                if socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok").await.is_err() {
                    return;
                }
            }
        });
    }
}

/// Pool de conexiones reutilizables contra una dirección.
pub struct Pool {
    addr: SocketAddr,
    libres: Mutex<Vec<TcpStream>>,
    creadas: AtomicUsize,
}

impl Pool {
    pub fn nuevo(addr: SocketAddr) -> Self {
        Self { addr, libres: Mutex::new(Vec::new()), creadas: AtomicUsize::new(0) }
    }

    pub fn creadas(&self) -> usize {
        self.creadas.load(Ordering::SeqCst)
    }

    async fn obtener(&self) -> io::Result<TcpStream> {
        if let Some(s) = self.libres.lock().await.pop() {
            return Ok(s);
        }
        self.creadas.fetch_add(1, Ordering::SeqCst);
        TcpStream::connect(self.addr).await
    }

    async fn devolver(&self, s: TcpStream) {
        self.libres.lock().await.push(s);
    }

    /// Una petición completa y su latencia.
    pub async fn peticion(&self) -> io::Result<Duration> {
        let inicio = Instant::now();
        let mut s = self.obtener().await?;
        s.write_all(b"GET / HTTP/1.1\r\nHost: local\r\nConnection: keep-alive\r\n\r\n").await?;
        let mut buf = [0u8; 256];
        let n = s.read(&mut buf).await?;
        if n == 0 {
            return Err(io::Error::other("conexión cerrada"));
        }
        self.devolver(s).await;
        Ok(inicio.elapsed())
    }
}

fn percentil(ordenadas: &[u128], p: f64) -> u128 {
    if ordenadas.is_empty() {
        return 0;
    }
    let i = ((ordenadas.len() as f64 - 1.0) * p).round() as usize;
    ordenadas[i]
}

async fn carga(n: usize, concurrencia: usize) -> BTreeMap<String, String> {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(servidor(listener));
    let pool = Arc::new(Pool::nuevo(addr));
    let limite = Arc::new(Semaphore::new(concurrencia));
    let inicio = Instant::now();
    let mut tareas = Vec::with_capacity(n);
    for _ in 0..n {
        let pool = pool.clone();
        let limite = limite.clone();
        tareas.push(tokio::spawn(async move {
            let _permiso = limite.acquire().await.expect("permiso");
            pool.peticion().await
        }));
    }
    let mut latencias = Vec::with_capacity(n);
    let mut errores = 0usize;
    for t in tareas {
        match t.await {
            Ok(Ok(d)) => latencias.push(d.as_micros()),
            _ => errores += 1,
        }
    }
    let total = inicio.elapsed();
    latencias.sort_unstable();
    let mut m = BTreeMap::new();
    m.insert("peticiones".into(), format!("{n}"));
    m.insert("concurrencia".into(), format!("{concurrencia}"));
    m.insert("errores".into(), format!("{errores}"));
    m.insert("conexiones creadas".into(), format!("{}", pool.creadas()));
    m.insert("tiempo total".into(), format!("{} ms", total.as_millis()));
    m.insert("throughput".into(), format!("{:.0} pet/s", n as f64 / total.as_secs_f64()));
    m.insert("latencia p50".into(), format!("{} µs", percentil(&latencias, 0.50)));
    m.insert("latencia p95".into(), format!("{} µs", percentil(&latencias, 0.95)));
    m.insert("latencia máx".into(), format!("{} µs", latencias.last().copied().unwrap_or(0)));
    m
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let n: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(10_000);
    let c: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(200);
    println!("red-async · servidor local + pool + {n} peticiones · concurrencia {c}");
    for (k, v) in carga(n, c).await {
        println!("  {k:20} {v}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn una_peticion_funciona() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(servidor(listener));
        let pool = Pool::nuevo(addr);
        let d = pool.peticion().await.unwrap();
        assert!(d.as_micros() > 0, "la latencia se mide");
    }

    #[tokio::test]
    async fn el_pool_reutiliza_conexiones() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(servidor(listener));
        let pool = Pool::nuevo(addr);
        pool.peticion().await.unwrap();
        let tras_una = pool.creadas();
        pool.peticion().await.unwrap();
        assert_eq!(pool.creadas(), tras_una, "la segunda debe reutilizar la conexión");
    }
}
