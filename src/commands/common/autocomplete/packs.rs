use crate::Context;
use poise::serenity_prelude::{AutocompleteChoice, CreateAutocompleteResponse};

pub async fn autocomplete_packs(ctx: Context<'_>, partial: &str) -> CreateAutocompleteResponse {
    let pack_service = &ctx.data().pack_service;

    let packs = pack_service.get_packs().await.unwrap_or_default();

    let matches = packs
        .into_iter()
        .filter(|pack| pack.starts_with(partial))
        .map(|pack| AutocompleteChoice::new(pack.clone(), pack))
        .collect::<Vec<_>>();

    CreateAutocompleteResponse::new().set_choices(matches)
}
