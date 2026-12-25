use crate::config::PammConfig;
use anyhow::bail;
use pamm_lib::application::pack::read::get_pack::GetPack;
use pamm_lib::application::repo::server::ServerRepoHandle;
use std::path::PathBuf;

#[derive(Debug)]
pub struct PackService {
    path: PathBuf,
}

impl PackService {
    pub fn new(config: &PammConfig) -> anyhow::Result<Self> {
        if !config.repo_path.is_dir() {
            bail!(
                "Repo path {} is not a directory",
                config.repo_path.display()
            );
        }

        Ok(Self {
            path: config.repo_path.clone(),
        })
    }

    pub async fn get_packs(&self) -> anyhow::Result<Vec<String>> {
        let handle = ServerRepoHandle::open(&self.path).await?;

        Ok(handle
            .get_all_pack_names()?
            .iter()
            .map(|s| s.to_string())
            .collect())
    }

    pub async fn get_visible_packs(&self) -> anyhow::Result<Vec<String>> {
        let handle = ServerRepoHandle::open(&self.path).await?;

        let packs = handle.get_all_pack_names()?;

        let mut visible = Vec::new();

        for pack in packs {
            let pack = handle.get_pack(pack).await?;
            if !pack.hidden {
                visible.push(pack.name);
            }
        }

        Ok(visible)
    }
}
