use super::combinators::*;
use super::primitives::*;
use super::stdp;
use super::{Parsable, Parser};

const AUTHDATA_SIZE: usize = 1024;

/// Данные для авторизации
#[derive(Debug, Clone, PartialEq)]
pub struct AuthData(pub(crate) [u8; AUTHDATA_SIZE]);
impl Parsable for AuthData {
    fn parser() -> impl Parser<Dest = Self> {
        map(take(AUTHDATA_SIZE, stdp::Byte), |authdata| {
            AuthData(authdata.try_into().unwrap_or([0; AUTHDATA_SIZE]))
        })
    }
}

/// Пара 'сокращённое название предмета' - 'его описание'
#[derive(Debug, Clone, PartialEq)]
pub struct AssetDsc {
    pub id: String,
    pub dsc: String,
}
impl Parsable for AssetDsc {
    fn parser() -> impl Parser<Dest = Self> {
        map(
            delimited(
                all2(strip_whitespace(tag("AssetDsc")), strip_whitespace(tag("{"))),
                permutation2(key_value("id", unquote()), key_value("dsc", unquote())),
                strip_whitespace(tag("}")),
            ),
            |(id, dsc)| AssetDsc { id, dsc },
        )
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Backet {
    pub asset_id: String,
    pub count: u32,
}
impl Parsable for Backet {
    fn parser() -> impl Parser<Dest = Self> {
        map(
            delimited(
                all2(strip_whitespace(tag("Backet")), strip_whitespace(tag("{"))),
                permutation2(key_value("asset_id", unquote()), key_value("count", stdp::U32)),
                strip_whitespace(tag("}")),
            ),
            |(asset_id, count)| Backet { asset_id, count },
        )
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UserCash {
    pub user_id: String,
    pub count: u32,
}
impl Parsable for UserCash {
    fn parser() -> impl Parser<Dest = Self> {
        map(
            delimited(
                all2(strip_whitespace(tag("UserCash")), strip_whitespace(tag("{"))),
                permutation2(key_value("user_id", unquote()), key_value("count", stdp::U32)),
                strip_whitespace(tag("}")),
            ),
            |(user_id, count)| UserCash { user_id, count },
        )
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UserBacket {
    pub user_id: String,
    pub backet: Backet,
}
impl Parsable for UserBacket {
    fn parser() -> impl Parser<Dest = Self> {
        map(
            delimited(
                all2(strip_whitespace(tag("UserBacket")), strip_whitespace(tag("{"))),
                permutation2(
                    key_value("user_id", unquote()),
                    key_value("backet", Backet::parser()),
                ),
                strip_whitespace(tag("}")),
            ),
            |(user_id, backet)| UserBacket { user_id, backet },
        )
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct UserBackets {
    pub user_id: String,
    pub backets: Vec<Backet>,
}
impl Parsable for UserBackets {
    fn parser() -> impl Parser<Dest = Self> {
        map(
            delimited(
                all2(strip_whitespace(tag("UserBackets")), strip_whitespace(tag("{"))),
                permutation2(
                    key_value("user_id", unquote()),
                    key_value("backets", list(Backet::parser())),
                ),
                strip_whitespace(tag("}")),
            ),
            |(user_id, backets)| UserBackets { user_id, backets },
        )
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Announcements(pub(crate) Vec<UserBackets>);
impl Parsable for Announcements {
    fn parser() -> impl Parser<Dest = Self> {
        fn from_vec(vec: Vec<UserBackets>) -> Announcements {
            Announcements(vec)
        }
        map(list(UserBackets::parser()), from_vec)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum LogKind {
    System(SystemLogKind),
    App(AppLogKind),
}
#[derive(Debug, Clone, PartialEq)]
pub enum SystemLogKind {
    Error(SystemLogErrorKind),
    Trace(SystemLogTraceKind),
}
#[derive(Debug, Clone, PartialEq)]
pub enum SystemLogTraceKind {
    SendRequest(String),
    GetResponse(String),
}
#[derive(Debug, Clone, PartialEq)]
pub enum SystemLogErrorKind {
    NetworkError(String),
    AccessDenied(String),
}
#[derive(Debug, Clone, PartialEq)]
pub enum AppLogKind {
    Error(AppLogErrorKind),
    Trace(AppLogTraceKind),
    Journal(AppLogJournalKind),
}
#[derive(Debug, Clone, PartialEq)]
pub enum AppLogErrorKind {
    LackOf(String),
    SystemError(String),
}
#[derive(Debug, Clone, PartialEq)]
pub enum AppLogTraceKind {
    Connect(Box<AuthData>),
    SendRequest(String),
    Check(Announcements),
    GetResponse(String),
}
#[derive(Debug, Clone, PartialEq)]
pub enum AppLogJournalKind {
    CreateUser { user_id: String, authorized_capital: u32 },
    DeleteUser { user_id: String },
    RegisterAsset { asset_id: String, user_id: String, liquidity: u32 },
    UnregisterAsset { asset_id: String, user_id: String },
    DepositCash(UserCash),
    WithdrawCash(UserCash),
    BuyAsset(UserBacket),
    SellAsset(UserBacket),
}
impl Parsable for SystemLogErrorKind {
    fn parser() -> impl Parser<Dest = Self> {
        preceded(
            tag("Error"),
            alt2(
                map(
                    preceded(strip_whitespace(tag("NetworkError")), strip_whitespace(unquote())),
                    SystemLogErrorKind::NetworkError,
                ),
                map(
                    preceded(strip_whitespace(tag("AccessDenied")), strip_whitespace(unquote())),
                    SystemLogErrorKind::AccessDenied,
                ),
            ),
        )
    }
}
impl Parsable for SystemLogTraceKind {
    fn parser() -> impl Parser<Dest = Self> {
        preceded(
            tag("Trace"),
            alt2(
                map(
                    preceded(strip_whitespace(tag("SendRequest")), strip_whitespace(unquote())),
                    SystemLogTraceKind::SendRequest,
                ),
                map(
                    preceded(strip_whitespace(tag("GetResponse")), strip_whitespace(unquote())),
                    SystemLogTraceKind::GetResponse,
                ),
            ),
        )
    }
}
impl Parsable for SystemLogKind {
    fn parser() -> impl Parser<Dest = Self> {
        strip_whitespace(preceded(
            tag("System::"),
            alt2(
                map(SystemLogTraceKind::parser(), SystemLogKind::Trace),
                map(SystemLogErrorKind::parser(), SystemLogKind::Error),
            ),
        ))
    }
}
impl Parsable for AppLogErrorKind {
    fn parser() -> impl Parser<Dest = Self> {
        preceded(
            tag("Error"),
            alt2(
                map(
                    preceded(strip_whitespace(tag("LackOf")), strip_whitespace(unquote())),
                    AppLogErrorKind::LackOf,
                ),
                map(
                    preceded(strip_whitespace(tag("SystemError")), strip_whitespace(unquote())),
                    AppLogErrorKind::SystemError,
                ),
            ),
        )
    }
}
impl Parsable for AppLogTraceKind {
    fn parser() -> impl Parser<Dest = Self> {
        preceded(
            tag("Trace"),
            alt4(
                map(
                    preceded(strip_whitespace(tag("Connect")), strip_whitespace(AuthData::parser())),
                    |authdata| AppLogTraceKind::Connect(Box::new(authdata)),
                ),
                map(
                    preceded(strip_whitespace(tag("SendRequest")), strip_whitespace(unquote())),
                    AppLogTraceKind::SendRequest,
                ),
                map(
                    preceded(strip_whitespace(tag("Check")), strip_whitespace(Announcements::parser())),
                    AppLogTraceKind::Check,
                ),
                map(
                    preceded(strip_whitespace(tag("GetResponse")), strip_whitespace(unquote())),
                    AppLogTraceKind::GetResponse,
                ),
            ),
        )
    }
}
impl Parsable for AppLogJournalKind {
    fn parser() -> impl Parser<Dest = Self> {
        preceded(
            tag("Journal"),
            alt8(
                map(
                    preceded(
                        strip_whitespace(tag("CreateUser")),
                        delimited(
                            tag("{"),
                            permutation2(
                                key_value("user_id", unquote()),
                                key_value("authorized_capital", stdp::U32),
                            ),
                            tag("}"),
                        ),
                    ),
                    |(user_id, authorized_capital)| AppLogJournalKind::CreateUser {
                        user_id,
                        authorized_capital,
                    },
                ),
                map(
                    preceded(
                        strip_whitespace(tag("DeleteUser")),
                        delimited(tag("{"), key_value("user_id", unquote()), tag("}")),
                    ),
                    |user_id| AppLogJournalKind::DeleteUser { user_id },
                ),
                map(
                    preceded(
                        strip_whitespace(tag("RegisterAsset")),
                        delimited(
                            tag("{"),
                            permutation3(
                                key_value("asset_id", unquote()),
                                key_value("user_id", unquote()),
                                key_value("liquidity", stdp::U32),
                            ),
                            tag("}"),
                        ),
                    ),
                    |(asset_id, user_id, liquidity)| AppLogJournalKind::RegisterAsset {
                        asset_id,
                        user_id,
                        liquidity,
                    },
                ),
                map(
                    preceded(
                        strip_whitespace(tag("UnregisterAsset")),
                        delimited(
                            tag("{"),
                            permutation2(
                                key_value("asset_id", unquote()),
                                key_value("user_id", unquote()),
                            ),
                            tag("}"),
                        ),
                    ),
                    |(asset_id, user_id)| AppLogJournalKind::UnregisterAsset { asset_id, user_id },
                ),
                map(
                    preceded(strip_whitespace(tag("DepositCash")), UserCash::parser()),
                    AppLogJournalKind::DepositCash,
                ),
                map(
                    preceded(strip_whitespace(tag("WithdrawCash")), UserCash::parser()),
                    AppLogJournalKind::WithdrawCash,
                ),
                map(
                    preceded(strip_whitespace(tag("BuyAsset")), UserBacket::parser()),
                    AppLogJournalKind::BuyAsset,
                ),
                map(
                    preceded(strip_whitespace(tag("SellAsset")), UserBacket::parser()),
                    AppLogJournalKind::SellAsset,
                ),
            ),
        )
    }
}
impl Parsable for AppLogKind {
    fn parser() -> impl Parser<Dest = Self> {
        strip_whitespace(preceded(
            tag("App::"),
            alt3(
                map(AppLogErrorKind::parser(), AppLogKind::Error),
                map(AppLogTraceKind::parser(), AppLogKind::Trace),
                map(AppLogJournalKind::parser(), AppLogKind::Journal),
            ),
        ))
    }
}
impl Parsable for LogKind {
    fn parser() -> impl Parser<Dest = Self> {
        strip_whitespace(alt2(
            map(SystemLogKind::parser(), LogKind::System),
            map(AppLogKind::parser(), LogKind::App),
        ))
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct LogLine {
    pub kind: LogKind,
    pub request_id: u32,
}
impl Parsable for LogLine {
    fn parser() -> impl Parser<Dest = Self> {
        map(
            all2(
                LogKind::parser(),
                strip_whitespace(preceded(tag("requestid="), stdp::U32)),
            ),
            |(kind, request_id)| LogLine { kind, request_id },
        )
    }
}
