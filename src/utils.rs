pub struct QueryBuilder {
    text: String,
    started_params: bool,
}

impl QueryBuilder {
    pub fn new(base: &str, endpoint: &str) -> Self {
        let mut text = base.to_string();
        text.push_str(endpoint);

        Self {
            text,
            started_params: base.contains('?'),
        }
    }

    pub fn add(&mut self, key: impl AsRef<str>, value: impl ToString) -> &mut Self {
        let key = urlencoding::encode(key.as_ref());

        let v = value.to_string();
        let value = urlencoding::encode(&v);

        if self.started_params {
            self.text.push('&');
        } else {
            self.text.push('?');
            self.started_params = true;
        }

        self.text.push_str(&key);
        self.text.push('=');
        self.text.push_str(&value);

        self
    }

    pub fn with(mut self, key: impl AsRef<str>, value: impl ToString) -> Self {
        self.add(key, value);
        self
    }

    pub fn maybe_with(self, key: impl AsRef<str>, value: Option<impl ToString>) -> Self {
        match value {
            Some(value) => self.with(key, value),
            None => self,
        }
    }

    pub fn build(self) -> String {
        self.text
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn to_string(&self) -> String {
        self.text.clone()
    }
}

#[cfg(test)]
mod tests {
    use crate::utils::QueryBuilder;

    #[test]
    fn test_query_builder() {
        let query = QueryBuilder::new("https://example.com", "/forecast")
            .with("hello", "world")
            .with("text", "goes here")
            .build();

        assert_eq!(
            query,
            "https://example.com/forecast?hello=world&text=goes%20here"
        );
    }
}
