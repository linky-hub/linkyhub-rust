use linkyhub::{apis::{links_api, profile_api}, models::LinksCreateRequest, LinkyHub};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = LinkyHub::builder()
        .api_key(std::env::var("LINKYHUB_API_KEY")?) // a personal API key
        .build();

    // Who am I?
    let me = profile_api::profile_get(&config).await?;
    println!("{:?}", me.data.username);

    // Short links
    let links = links_api::links_list(&config).await?;
    println!("{} links", links.data.len());

    links_api::links_create(&config, LinksCreateRequest::new("https://example.com".into()), None).await?;
    Ok(())
}
