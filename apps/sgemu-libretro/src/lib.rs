//! sgemu as a loadable core library: exports both libretro (`retro_*`) and emuforge C
//! (`emuforge_*`) interfaces over the core that sgemu's app plays.

use std::path::Path;

use forge_c::forge_app::files;
use forge_c::{Assets, Identity};

const ASSETS: Assets = Assets {
    system_id: "sg1000",
    system_name: "Sega SG-1000 / SC-3000",
    controller_svg: Some(include_str!("../../../assets/controller/sgemu-controller.svg")),
    controller_layout: Some(include_str!("../../../assets/controller/sgemu-layout.toml")),
    icon_png: Some(include_bytes!("../../../packaging/linux/sgemu.png")),
    license: "MPL-2.0",
    repository: "emuforge/sgemu",
    identify: Some(identify),
};

fn identify(path: &Path) -> Result<Identity, String> {
    let data = files::read_game(path, sgemu::EMULATOR.files)?;
    Ok(Identity { id: files::game_id(&data), ..Identity::default() })
}

forge_libretro::export!(sgemu::CORE);
forge_c::export!(sgemu::CORE, ASSETS);
