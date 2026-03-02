use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub enum Entry {
    Comment,
    Label,
    State,
    ConversationLock,
}
