pub trait Show {
    fn show(&self) -> String;
    fn shout(&self) -> String { self.show().to_uppercase() }
}
pub struct Sq(pub u32);
impl Show for Sq {
    fn show(&self) -> String { format!("sq {}", self.0) }
}
pub fn describe(s: &dyn Show) -> String { s.show() }
pub fn loud<T: Show>(s: &T) -> String { s.shout() }
