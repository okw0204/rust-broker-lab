//! 同期・メモリ内の単一キューを使った学習用ブローカー。

use std::collections::{HashMap, VecDeque};

/// メッセージを投入順に保持するブローカー。
#[derive(Default)]
pub struct Broker {
    messages: VecDeque<String>,
    processings: HashMap<u64, String>,
    next_id: u64,
}

impl Broker {
    /// 空のブローカーを作る。
    pub fn new() -> Self {
        Self::default()
    }

    /// 本文の所有権を受け取り、キューの末尾に入れる。
    pub fn publish(&mut self, message: String) {
        self.messages.push_back(message);
    }

    /// 先頭の本文と id を取り出して所有権を返す。空なら `None` を返す。
    pub fn receive(&mut self) -> Option<(u64, String)> {
        let received = self.messages.pop_front()?;
        let id = self.next_id;
        self.next_id = self.next_id + 1;
        self.processings.insert(id, received.clone());
        Some((id, received))
    }

    /// id に対応する処理中の本文を取り除き、処理を終了する。
    pub fn ack(&mut self, id: u64) -> Result<(), &'static str> {
        self.processings.remove(&id).ok_or("not found")?;
        Ok(())
    }

    /// id に対応する処理中の本文を取り除き、待機キューの末尾に戻す。
    pub fn nack(&mut self, id: u64) -> Result<(), &'static str> {
        let processing = self.processings.remove(&id).ok_or("not found")?;
        self.messages.push_back(processing);
        Ok(())
    }

    /// 先頭の本文を取り出さずに読む。空なら `None` を返す。
    pub fn peek(&self) -> Option<&String> {
        self.messages.get(0)
    }
}
