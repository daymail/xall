// Automatically generated code by build.rs. Do not modify manually.

#[path = "../plugins/wallwatch/root.rs"]
pub mod wallwatch_plugin;


pub fn load_all_plugins(map: &mut std::collections::HashMap<String, Box<dyn crate::traits::XAllPlugin>>) {
    let p = Box::new(crate::core::generated_plugins::wallwatch_plugin::WallwatchPlugin::new());
let n_key = crate::traits::XAllPlugin::identity(&*p).name.to_string();
                                map.insert(n_key, p as Box<dyn crate::traits::XAllPlugin>);

}
