use serde::{Deserialize, Serialize};
use talktown_core::date::SimDate;
use talktown_core::entity::PersonId;

use crate::belief::EvidenceKind;

/// A conversation between two characters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conversation {
    pub initiator: PersonId,
    pub recipient: PersonId,
    pub subject: Option<PersonId>,
    pub turns: Vec<Turn>,
    pub date: SimDate,
    pub phone_call: bool,
    /// Knowledge exchanged during this conversation.
    pub knowledge_transfers: Vec<KnowledgeTransfer>,
}

/// A single turn in a conversation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Turn {
    pub speaker: PersonId,
    pub move_type: DialogueMove,
    pub dialogue_line: Option<String>,
}

/// Dialogue moves (acts).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DialogueMove {
    Greeting,
    SelfIntroduction,
    AskAbout { about: PersonId },
    TellAbout { about: PersonId, feature: String },
    LieAbout { about: PersonId, feature: String },
    Farewell,
    Acknowledge,
    Question,
    Answer,
}

/// Record of knowledge transferred during conversation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeTransfer {
    pub speaker: PersonId,
    pub listener: PersonId,
    pub about: PersonId,
    pub feature_type: String,
    pub value: String,
    pub evidence_kind: EvidenceKind,
}

impl Conversation {
    pub fn new(initiator: PersonId, recipient: PersonId, date: SimDate) -> Self {
        Self {
            initiator,
            recipient,
            subject: None,
            turns: Vec::new(),
            date,
            phone_call: false,
            knowledge_transfers: Vec::new(),
        }
    }

    pub fn add_turn(&mut self, speaker: PersonId, move_type: DialogueMove, line: Option<String>) {
        self.turns.push(Turn {
            speaker,
            move_type,
            dialogue_line: line,
        });
    }

    pub fn record_transfer(&mut self, transfer: KnowledgeTransfer) {
        self.knowledge_transfers.push(transfer);
    }

    pub fn turn_count(&self) -> usize {
        self.turns.len()
    }

    /// Get all eavesdroppers - people present but not participating.
    pub fn completed_turns_with_dialogue(&self) -> Vec<&Turn> {
        self.turns
            .iter()
            .filter(|t| t.dialogue_line.is_some())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use slotmap::SlotMap;

    fn make_ids() -> (PersonId, PersonId, PersonId) {
        let mut map: SlotMap<PersonId, ()> = SlotMap::with_key();
        (map.insert(()), map.insert(()), map.insert(()))
    }

    #[test]
    fn test_conversation_creation() {
        let (a, b, _) = make_ids();
        let convo = Conversation::new(a, b, SimDate::new(1979, 8, 19));
        assert_eq!(convo.initiator, a);
        assert_eq!(convo.recipient, b);
        assert_eq!(convo.turn_count(), 0);
    }

    #[test]
    fn test_add_turns() {
        let (a, b, _) = make_ids();
        let mut convo = Conversation::new(a, b, SimDate::new(1979, 8, 19));
        convo.add_turn(a, DialogueMove::Greeting, Some("Hello!".to_string()));
        convo.add_turn(b, DialogueMove::Greeting, Some("Hi there!".to_string()));
        assert_eq!(convo.turn_count(), 2);
    }

    #[test]
    fn test_knowledge_transfer() {
        let (a, b, c) = make_ids();
        let mut convo = Conversation::new(a, b, SimDate::new(1979, 8, 19));
        convo.record_transfer(KnowledgeTransfer {
            speaker: a,
            listener: b,
            about: c,
            feature_type: "hair color".to_string(),
            value: "brown".to_string(),
            evidence_kind: EvidenceKind::Statement,
        });
        assert_eq!(convo.knowledge_transfers.len(), 1);
    }

    #[test]
    fn test_completed_turns_with_dialogue() {
        let (a, b, _) = make_ids();
        let mut convo = Conversation::new(a, b, SimDate::new(1979, 8, 19));
        convo.add_turn(a, DialogueMove::Greeting, Some("Hello!".to_string()));
        convo.add_turn(b, DialogueMove::Acknowledge, None); // No spoken line
        convo.add_turn(b, DialogueMove::Farewell, Some("Bye!".to_string()));
        let spoken = convo.completed_turns_with_dialogue();
        assert_eq!(spoken.len(), 2);
    }

    #[test]
    fn test_dialogue_moves() {
        let (_a, _b, c) = make_ids();
        let moves = vec![
            DialogueMove::Greeting,
            DialogueMove::SelfIntroduction,
            DialogueMove::AskAbout { about: c },
            DialogueMove::TellAbout {
                about: c,
                feature: "name".to_string(),
            },
            DialogueMove::LieAbout {
                about: c,
                feature: "age".to_string(),
            },
            DialogueMove::Farewell,
            DialogueMove::Acknowledge,
            DialogueMove::Question,
            DialogueMove::Answer,
        ];
        assert_eq!(moves.len(), 9);
    }
}
