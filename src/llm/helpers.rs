use crate::llm::Message;

pub fn append_history(messages: &mut Vec<Message>, role: String, content: String) {
    messages.push(Message { role, content });
}
