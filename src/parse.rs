/// Трейт, чтобы **реализовывать** и **требовать** метод 'распарсь и покажи,
/// что распарсить осталось'
pub trait Parser {
    type Dest;
    fn parse<'a>(&self, input: &'a str) -> Result<(&'a str, Self::Dest), ()>;
}
/// Вспомогательный трейт, чтобы писать собственный десериализатор
/// (по решаемой задаче - отдалённый аналог `serde::Deserialize`)
pub trait Parsable: Sized {
    fn parser() -> impl Parser<Dest = Self>;
}

pub(crate) mod combinators;
mod domain;
pub(crate) mod primitives;
pub(crate) mod stdp;

pub use domain::*;

#[cfg(test)]
pub(crate) use combinators::*;
#[cfg(test)]
pub(crate) use primitives::*;

/// Обёртка для парсинга произвольного [Parsable] типа
pub fn just_parse<T: Parsable>(input: &str) -> Result<(&str, T), ()> {
    T::parser().parse(input)
}

#[cfg(test)]
mod tests;
