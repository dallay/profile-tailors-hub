use laravel::config::Section;

#[derive(Clone, Section)]
pub struct LinksPublic {
    #[env("LINKS_PUBLIC_URL")]
    pub public_url: Option<String>,
}
