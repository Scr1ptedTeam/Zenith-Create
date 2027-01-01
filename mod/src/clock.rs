//! Rust's wasm32-unknown-unknown target has no wall clock. Use Horizon Util.getMillis.
use std::time::Duration;
use std::sync::atomic::{AtomicU64, Ordering};
static MILLIS:AtomicU64=AtomicU64::new(0);
pub fn sample(h:&dyn mod_api::ClientHost){MILLIS.fetch_max(h.millis(),Ordering::Relaxed);}
#[derive(Clone,Copy,Debug,Eq,PartialEq,Ord,PartialOrd)]
pub struct Instant(pub Duration);
impl Instant{
 pub fn now()->Self{ Self(Duration::from_millis(MILLIS.load(Ordering::Relaxed))) }
 pub fn elapsed(self)->Duration{Self::now().duration_since(self)}
 pub fn duration_since(self,old:Self)->Duration{self.0.saturating_sub(old.0)}
}
impl std::ops::Add<Duration> for Instant{
 type Output=Self;
 fn add(self,d:Duration)->Self{Self(self.0+d)}
}