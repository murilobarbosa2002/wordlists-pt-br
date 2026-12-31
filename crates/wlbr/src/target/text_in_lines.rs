use std::borrow::Cow;

pub struct TextInLines<'a> {
    pub text: Cow<'a, str>,
    numbers: Option<Vec<usize>>,
}

impl<'a> TextInLines<'a> {
    pub fn unchanged(text: &'a str) -> Self {
        Self {
            text: Cow::Borrowed(text),
            numbers: None,
        }
    }

    pub fn changed(text: String, numbers: Vec<usize>) -> Self {
        Self {
            text: Cow::Owned(text),
            numbers: Some(numbers),
        }
    }

    pub fn number_in_the_file(&self, index: usize) -> usize {
        self.numbers
            .as_ref()
            .map_or(index + 1, |numbers| numbers[index])
    }
}
