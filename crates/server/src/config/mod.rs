mod accounts;
mod brand;
mod claims;
mod cors;
mod database;
mod legal;
mod oidc;
mod proxies;
mod shares;

pub use accounts::{Accounts, GITLAB, INFOMANIAK, SignInProvider};
pub use brand::{Brand, BrandProps};
pub use claims::RequiredClaim;
pub use legal::Legal;
pub use oidc::{OIDC_IDS, oidc_providers};
pub use proxies::Proxies;
pub use shares::{Limits, Shares};
