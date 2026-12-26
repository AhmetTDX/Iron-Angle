use std::env;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut bind_addr = String::from("0.0.0.0:7777");
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--bind" | "-b" => {
                if let Some(val) = args.next() {
                    bind_addr = val;
                } else {
                    anyhow::bail!("--bind requires an address argument (e.g. 0.0.0.0:7777)");
                }
            }
            "--help" | "-h" => {
                println!("IRON ANGLE Dedicated Multiplayer Server (UDP + TCP WebSocket)");
                println!("Usage: iron-angle-server [--bind <ADDR>]");
                println!("  --bind, -b <ADDR>   Listen address for both UDP & TCP (default: 0.0.0.0:7777)");
                return Ok(());
            }
            other => {
                anyhow::bail!("Unknown argument '{other}'. Use --help for usage.");
            }
        }
    }

    let handle = game_server::start_server(&bind_addr).await?;
    println!("IRON ANGLE sunucusu başlatıldı (UDP + TCP WebSocket)!");
    println!("  Dinlenen adres : {} (UDP & TCP)", handle.local_addr());
    println!("  Yerel UDP      : {}", handle.local_udp_addr());
    println!("  Yerel WS URL   : {}", handle.local_ws_url());
    println!("  LAN paylaşım   : {}", handle.share_addr());
    println!("  playit.gg UDP  : 127.0.0.1:{} -> playit.gg UDP tüneli", handle.local_addr().port());
    println!("Kapatmak için Ctrl+C tuşlarına basın.");

    tokio::signal::ctrl_c().await?;
    println!("\nSunucu kapatılıyor...");
    handle.wait_shutdown().await;
    println!("Sunucu temiz şekilde kapatıldı.");
    Ok(())
}
