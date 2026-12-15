//! Built-in providers: Calculator, Command, Session, Settings.
//!
//! Apps is intentionally absent — it depends on
//! `gtk::gio_unix::DesktopAppInfo` and so lives in `mshell-frame`
//! alongside the rest of the GTK code.

pub mod ai;
pub mod archpkgs;
pub(crate) mod bg_cache;
pub mod bluetooth;
pub(crate) mod calc_expr;
pub mod calculator;
pub mod case_convert;
pub mod command;
pub mod emoji;
pub mod file_search;
pub mod mctl;
pub mod nvim;
pub mod pass;
pub mod pass_autotype;
pub mod playerctl;
pub mod provider_list;
pub mod scripts;
pub mod session;
pub mod settings;
pub mod ssh;
pub mod symbols;
mod symbols_math;
pub mod systemd;
pub mod tmux;
pub mod tools;
pub mod webapp;
pub mod websearch;
pub mod wireplumber;
pub mod youtube;

pub use ai::AiProvider;
pub use archpkgs::ArchLinuxPkgsProvider;
pub use bluetooth::BluetoothProvider;
pub use calculator::CalculatorProvider;
pub use case_convert::CaseConvertProvider;
pub use command::CommandProvider;
pub use emoji::EmojiProvider;
pub use file_search::{ContentSearchProvider, FileSearchProvider};
pub use mctl::MctlProvider;
pub use nvim::NvimProvider;
pub use pass::PassProvider;
pub use playerctl::PlayerctlProvider;
pub use provider_list::ProviderListProvider;
pub use scripts::ScriptsProvider;
pub use session::{SessionAction, SessionActionId, SessionProvider};
pub use settings::{SettingsProvider, SettingsSection};
pub use ssh::SshProvider;
pub use symbols::SymbolsProvider;
pub use systemd::SystemdProvider;
pub use tmux::TmuxProvider;
pub use webapp::WebappProvider;
pub use websearch::WebsearchProvider;
pub use wireplumber::WireplumberProvider;
pub use youtube::YoutubeProvider;
