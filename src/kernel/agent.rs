pub struct AgentInfo {
    pub is_parallel: bool,
    pub is_llm: bool,
}

pub trait Agent<T, R> {
    fn get_agent_info(&self) -> AgentInfo;
    fn get_template(&self, template_name: &str) -> String;
    fn call(&self, args: T) -> R;
}
