use std::collections::{HashMap, VecDeque, hash_map::Entry};

const MAX_MESSAGE_SIZE: usize = 4 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum BrokerError {
    QueueAlreadyExist,
    QueueNotFound,
    MessageTooLarge,
}

pub struct Broker {
    queues: HashMap<String, VecDeque<Vec<u8>>>,
}

impl Broker {
    pub fn new() -> Self {
        Self {
            queues: HashMap::new(),
        }
    }

    pub fn create_queue(&mut self, name: &str) -> Result<(), BrokerError> {
        match self.queues.entry(name.to_owned()) {
            Entry::Occupied(_) => Err(BrokerError::QueueAlreadyExist),
            Entry::Vacant(entry) => {
                entry.insert(VecDeque::new());
                Ok(())
            }
        }
    }

    pub fn push(&mut self, queue: &str, message: &[u8]) -> Result<(), BrokerError> {
        let queue = self
            .queues
            .get_mut(queue)
            .ok_or(BrokerError::QueueNotFound)?;

        if message.len() > MAX_MESSAGE_SIZE {
            return Err(BrokerError::MessageTooLarge);
        }

        queue.push_back(message.to_vec());

        Ok(())
    }

    pub fn pop(&mut self, queue: &str) -> Result<Option<Vec<u8>>, BrokerError> {
        let queue = self
            .queues
            .get_mut(queue)
            .ok_or(BrokerError::QueueNotFound)?;

        Ok(queue.pop_front())
    }

    pub fn len(&self, queue: &str) -> Result<usize, BrokerError> {
        let queue = self.queues.get(queue).ok_or(BrokerError::QueueNotFound)?;

        Ok(queue.len())
    }

    pub fn queues(&self) -> impl Iterator<Item = &str> + '_ {
        self.queues.keys().map(String::as_str)
    }

    pub fn delete_queue(&mut self, queue: &str) -> Result<(), BrokerError> {
        self.queues
            .remove(queue)
            .ok_or(BrokerError::QueueNotFound)?;

        Ok(())
    }
}

impl Default for Broker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
