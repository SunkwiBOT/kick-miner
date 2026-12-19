// ! The app using the kit: its name, its own version, its GitHub repository
// and the user agent it sends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct App {
    pub name: &'static str,
    pub version: &'static str,
    pub repository_url: &'static str,
    pub user_agent: String,
}

impl App {
    // ! How a message the app sends names it.
    pub fn signature(&self) -> String {
        format!("{} • v{}", self.name, self.version)
    }
}
