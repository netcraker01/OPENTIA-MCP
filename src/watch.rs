//! Observador de envelopes oversize en el canal de entrada stdio.
//!
//! rmcp descarta en silencio las líneas JSON-RPC que exceden el límite del
//! transporte. Este envoltorio solo **observa** los bytes que pasan: cuenta la
//! longitud de cada línea y registra en `stderr` un evento sin contenido cuando
//! una línea supera el límite. No altera los datos ni el descarte real.

use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};

use tokio::io::{AsyncRead, ReadBuf};

pub struct OversizeWatch<R> {
    inner: R,
    max: usize,
    line_len: usize,
    flagged: bool,
    discarded: usize,
}

impl<R> OversizeWatch<R> {
    pub fn new(inner: R, max: usize) -> Self {
        Self {
            inner,
            max,
            line_len: 0,
            flagged: false,
            discarded: 0,
        }
    }

    /// Número de líneas que superaron el límite desde el inicio.
    pub fn discarded(&self) -> usize {
        self.discarded
    }

    fn scan(&mut self, bytes: &[u8]) {
        for &b in bytes {
            if b == b'\n' {
                self.line_len = 0;
                self.flagged = false;
            } else {
                self.line_len += 1;
                if self.line_len > self.max && !self.flagged {
                    self.flagged = true;
                    self.discarded += 1;
                    // Solo metadatos: nunca el contenido de la línea.
                    eprintln!(
                        "opentia_mcp envelope_oversize discarded limit_bytes={}",
                        self.max
                    );
                }
            }
        }
    }
}

impl<R: AsyncRead + Unpin> AsyncRead for OversizeWatch<R> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let before = buf.filled().len();
        match Pin::new(&mut self.inner).poll_read(cx, buf) {
            Poll::Ready(Ok(())) => {
                let new_bytes = &buf.filled()[before..];
                self.scan(new_bytes);
                Poll::Ready(Ok(()))
            }
            other => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncReadExt;

    #[tokio::test]
    async fn counts_oversize_lines_without_altering_data() {
        let data: &[u8] = b"short\nAAAAAAAAAAAAAAAAAAAA\nok\n";
        let mut watch = OversizeWatch::new(data, 8);
        let mut out = Vec::new();
        watch.read_to_end(&mut out).await.unwrap();
        assert_eq!(out, data, "el observador no debe alterar los bytes");
        assert_eq!(watch.discarded(), 1);
    }

    #[tokio::test]
    async fn line_at_limit_is_not_flagged() {
        let data: &[u8] = b"12345678\n";
        let mut watch = OversizeWatch::new(data, 8);
        let mut out = Vec::new();
        watch.read_to_end(&mut out).await.unwrap();
        assert_eq!(watch.discarded(), 0);
    }

    #[tokio::test]
    async fn one_oversize_line_is_counted_once_across_reads() {
        // Línea de 20 bytes que llega en fragmentos pequeños: se cuenta una vez.
        let data: &[u8] = b"AAAAAAAAAAAAAAAAAAAA\n";
        let mut watch = OversizeWatch::new(data, 8);
        let mut buf = [0u8; 3];
        loop {
            let n = watch.read(&mut buf).await.unwrap();
            if n == 0 {
                break;
            }
        }
        assert_eq!(watch.discarded(), 1);
    }
}
