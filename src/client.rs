#[derive(Debug)]
pub struct Client {
    pub(crate) http: reqwest::Client,
    pub(crate) get_card_info_url: reqwest::Url,
}

#[derive(Debug, Default)]
pub struct ClientBuilder {
    base_url: Option<String>,
    user_agent: Option<String>,
}

impl ClientBuilder {
    pub fn build(self) -> Result<Client, crate::error::Error> {
        let base_url = reqwest::Url::parse(
            self.base_url
                .as_ref()
                .map_or("https://db.ygoprodeck.com/api/v7/", String::as_ref),
        )?;
        let get_card_info_url = base_url.join("cardinfo.php")?;

        Ok(Client {
            http: reqwest::Client::builder()
                .user_agent(self.user_agent.as_ref().map_or("ygo-api", String::as_ref))
                .build()?,
            get_card_info_url: get_card_info_url,
        })
    }

    pub fn base_url(mut self, url: String) -> Self {
        self.base_url = Some(url);
        self
    }

    pub fn user_agent(mut self, user_agent: String) -> Self {
        self.user_agent = Some(user_agent);
        self
    }
}

impl Client {
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }
}
