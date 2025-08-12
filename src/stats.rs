use std::fmt;

// Base storage type for all stats
pub type StatBaseValue = i32;

// Unique identifier for stats
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct StatId(u32);

#[macro_export]
macro_rules! define_stats {
    ( $( ($name:ident, $id:expr) ),* $(,)? ) => {
        $(
            pub const $name: StatId = StatId($id);
        )*

        impl StatId {
            // Get string name for a stat (returns None if not found)
            pub fn name(&self) -> Option<&'static str> {
                match self.0 {
                    $(
                        $id => Some(stringify!($name)),
                    )*
                    _ => None
                }
            }
        }

        impl fmt::Debug for StatId {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                match self.name() {
                    Some(name) => write!(f, "StatId({} - {})", self.0, name),
                    None => write!(f, "StatId({} - Unknown)", self.0),
                }
            }
        }
    }
}

// Use the macro
define_stats!(
    (STRENGTH, 1),
    (DEXTERITY, 2),
    (CONSTITUTION, 3),
    (INTELLIGENCE, 4),
    (PHYSICAL_DAMAGE, 101),
    (HEALTH, 102),
    (MANA, 103),
    (ATTACK_SPEED, 104),
    (CRITICAL_CHANCE, 105),
);
