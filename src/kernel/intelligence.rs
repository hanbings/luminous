use crate::{
    kernel::agent::Agent, kernel::memory::MemoryIndexable,
    kernel::persistence::PersonalityIndexable,
};

pub trait ShortTermMemoryAgent:
    Agent<String, String> + MemoryIndexable<String, String, String>
{
}
pub trait LongTermMemoryAgent:
    Agent<String, String> + MemoryIndexable<String, String, String>
{
}
pub trait PersonalityAgent:
    Agent<String, String> + PersonalityIndexable<String, String, String>
{
}
pub trait MultimodalRecognitionExtractor: Agent<String, String> {}
pub trait MemoryExtractor: Agent<String, String> {}

pub struct BionicIntelligence {
    // agents
    pub short_term_agent: Box<dyn ShortTermMemoryAgent>,
    pub long_term_agent: Box<dyn LongTermMemoryAgent>,
    pub personality: Box<dyn PersonalityAgent>,
    // extractors
    pub multimodal_extractor: Box<dyn MultimodalRecognitionExtractor>,
    pub memory_extractor: Box<dyn MemoryExtractor>,
}
