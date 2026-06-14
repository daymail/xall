use std::env;
use std::process;
use crate::core::xall::XAll;
use crate::core::launcher::xall_menu;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "xall")]
#[command(author = "XAll Microkernel FD")]
#[command(version = env!("CARGO_PKG_VERSION"))]
struct Cli{
    #[arg(short = 'l', long = "list", help = "list installed/loaded plugins")]
    list_menu: bool,
    #[arg(short = 'p', long = "plugin", value_name = "PLUGIN_NAME")]
    target_plugin: Option<String>,
    #[arg(short = 'r', long = "refresh_cfg", help = "config refresh")]
    refresh_config: bool,
    #[arg(short = 'd', long = "dev", value_name = "LOCAL_PATH", help = "in-plugin devmake (custom plugin builds)")]
    dev_path: Option<String>,
}

pub fn initialize(){
    let args = Cli::parse();
    let mut cache_mgr = crate::core::xconf::cache::CacheMgr::new();
    if let Some(ref path) = args.dev_path{
        cache_mgr.dev_override(path);
    }
    let main_config = match cache_mgr.load_active_config(args.refresh_config){
        Ok(config) => config,
        Err(err) =>{
            eprintln!("\x1b[1;31m[XL PANIC]\x1b[0m Verification layer intercepted a critical failure:");
            eprintln!(" > {}", err);
            std::process::exit(1);
        }
    };

    if args.list_menu{
        if let Some(plugin) = xall_menu(){
            let mut xapp = XAll::new(Some(&plugin), main_config);
            xecute(&mut xapp);
        }else{return;}
    }else{
        let mut xapp = XAll::new(args.target_plugin.as_deref(), main_config);
        xecute(&mut xapp);
    }
}

fn xecute(xapp: &mut XAll){
    if let Err(err) = xapp.run(){
        let _ = crossterm::terminal::disable_raw_mode();
        eprint!("\x1b[1;31m[XALL CORE CRITICAL FAILURE]\x1b[0m Runtime subsystem crashed!");
        eprintln!(" E-INFO: {}", err);
        process::exit(1);
    }
}
