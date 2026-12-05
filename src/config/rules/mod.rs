pub mod common;
pub mod compiled;
pub(super) mod file;
#[cfg(test)]
mod tests;

// can't be bothered to type it all out manually, define a macro instead
// it basically just generates all the ifs for us lol
macro_rules! snippet_addassign_item {
    // clone => rhs always overrides self via clone
    ($self:ident, $rhs:ident, clone $name:ident) => {
        if $rhs.$name.is_some() {
            $self.$name = $rhs.$name.clone()
        }
    };
    // move => rhs always overrides self via move/copy
    ($self:ident, $rhs:ident, move $name:ident) => {
        if $rhs.$name.is_some() {
            $self.$name = $rhs.$name
        }
    };
    // max => take the max of self and rhs
    ($self:ident, $rhs:ident, max $name:ident) => {
        if let Some(rhs_val) = $rhs.$name {
            if let Some(self_val) = $self.$name {
                $self.$name = Some(rhs_val.max(self_val));
            } else {
                $self.$name = Some(rhs_val);
            }
        }
    };
    // min => take the min of self and rhs
    ($self:ident, $rhs:ident, min $name:ident) => {
        if let Some(rhs_val) = $rhs.$name {
            if let Some(self_val) = $self.$name {
                $self.$name = Some(rhs_val.min(self_val));
            } else {
                $self.$name = Some(rhs_val);
            }
        }
    };
    // append => append the list from rhs into self
    ($self:ident, $rhs:ident, append $name:ident) => {
        if let Some(ref rhs_val) = $rhs.$name {
            if let Some(ref self_val) = $self.$name {
                $self.$name = Some(self_val.iter().chain(rhs_val.iter()).cloned().collect());
            } else {
                $self.$name = Some(rhs_val.clone());
            }
        }
    };
    // appendarc => append but for Arc<HashSet<T>>
    ($self:ident, $rhs:ident, appendset $name:ident) => {
        if let Some(ref rhs_val) = $rhs.$name {
            if let Some(ref self_val) = $self.$name {
                $self.$name = Some(
                    self_val
                        .iter()
                        .chain(rhs_val.iter())
                        .cloned()
                        .collect::<::std::collections::HashSet<_>>()
                        .into(),
                );
            } else {
                $self.$name = Some(rhs_val.clone());
            }
        }
    };
    // add => use AddAssign impl
    ($self:ident, $rhs:ident, add $name:ident) => {
        if let Some(ref rhs_val) = $rhs.$name {
            if let Some(mut self_val) = $self.$name.clone() {
                self_val += &rhs_val;
                $self.$name = Some(self_val);
            } else {
                $self.$name = Some(rhs_val.clone());
            }
        }
    };
    // mul => use MulAssign impl
    ($self:ident, $rhs:ident, mul $name:ident) => {
        if let Some(ref rhs_val) = $rhs.$name {
            if let Some(mut self_val) = $self.$name.clone() {
                self_val *= &rhs_val;
                $self.$name = Some(self_val);
            } else {
                $self.$name = Some(rhs_val.clone());
            }
        }
    };
}
macro_rules! snippet_addassign {
    ($self:ident, $rhs:ident; $($mode:tt $name:ident),+ $(,)?) => {
        $($crate::config::rules::snippet_addassign_item!($self, $rhs, $mode $name);)+
    };
}
// export macros locally to submodules
use snippet_addassign;
use snippet_addassign_item;
