use std::collections::HashMap;

use regex::Regex;

pub struct SimpleTokenizer {
    vocab: HashMap<String, usize>,
    id_to_token: HashMap<usize, String>,
    tokenizer_re: Regex,
    cleanup_re: Regex,
    unk_id: usize,
}

impl SimpleTokenizer {
    pub fn new(vocab: HashMap<String, usize>) -> Self {
        let id_to_token: HashMap<usize, String> = vocab
            .iter()
            .map(|(token, &id)| (id, token.into()))
            .collect();

        let tokenizer_re =
            Regex::new(r#"([,.:;?_!"()\"]|--|\s)"#).expect("Failed to initialize tokenizer_re");
        let cleanup_re =
            Regex::new(r#"\s+([,.?!"()\'])"#).expect("Failed to initialize cleanup_re");

        let unk_id = vocab
            .get("<|unk|>")
            .map(|&id| id)
            .expect("Missing the context token '<|unk|>' in vocab");

        Self {
            vocab,
            id_to_token,
            tokenizer_re,
            cleanup_re,
            unk_id,
        }
    }

    pub fn encode(&self, text: &str) -> Result<Vec<usize>, Box<dyn std::error::Error>> {
        let tokens = self.tokenize(text);
        let ids: Result<Vec<usize>, Box<dyn std::error::Error>> = tokens
            .iter()
            .map(|&token| {
                self.vocab
                    .get(token)
                    .map(|&id| id)
                    .ok_or_else(|| format!("Token not found '{token}'").into())
            })
            .collect();
        ids
    }

    pub fn encode_with_unk(&self, text: &str) -> Vec<usize> {
        let tokens = self.tokenize(text);
        let ids: Vec<usize> = tokens
            .iter()
            .map(|&token| self.vocab.get(token).map(|&id| id).unwrap_or(self.unk_id))
            .collect();
        ids
    }

    pub fn decode(&self, ids: Vec<usize>) -> Result<String, Box<dyn std::error::Error + 'static>> {
        let tokens: Result<Vec<&str>, Box<dyn std::error::Error>> = ids
            .iter()
            .map(|id| {
                self.id_to_token
                    .get(id)
                    .map(|s| s.as_str())
                    .ok_or_else(|| format!("Token-id not found '{id}'").into())
            })
            .collect();

        tokens.map(|token_vec| {
            let text = token_vec.join(" ");
            self.cleanup_re.replace_all(&text, "$1").to_string()
        })
    }
}

impl SimpleTokenizer {
    fn tokenize<'a>(&self, text: &'a str) -> Vec<&'a str> {
        let mut result: Vec<&str> = Vec::new();
        let mut last_end = 0;

        for m in self.tokenizer_re.find_iter(text) {
            let start = m.start();

            let content = &text[last_end..start];

            if !content.trim().is_empty() {
                result.push(content);
            }

            let delimiter = m.as_str();

            if !delimiter.trim().is_empty() {
                result.push(delimiter);
            }

            last_end = m.end();
        }

        let final_slice = &text[last_end..];
        if !final_slice.trim().is_empty() {
            result.push(final_slice);
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_round_trip() {
        let mut vocab = HashMap::new();
        vocab.insert("Hello".to_string(), 0);
        vocab.insert(",".to_string(), 1);
        vocab.insert("world".to_string(), 2);
        vocab.insert(".".to_string(), 3);

        let tokenizer = SimpleTokenizer::new(vocab);
        let text = "Hello, world.";

        let tokens = tokenizer.encode(text).unwrap();
        assert_eq!(vec![0, 1, 2, 3], tokens);

        let text = tokenizer.decode(tokens).unwrap();
        assert_eq!("Hello, world.", text);
    }
}
