#[derive(Debug, Clone)]

pub enum EffectLifespan{
    Duration(std::time::Duration),
    Continuous
}

pub struct PluginEffect{
    pub p_id: u16,
    pub lifespan: EffectLifespan,
    pub started_at: std::time::Instant,
    pub callback: Box<dyn FnMut(&mut crate::core::XAllContext) + Send>
}
