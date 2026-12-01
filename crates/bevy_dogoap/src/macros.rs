//! Conveniece macros

/// Registers [`DatumComponent`](crate::prelude::DatumComponent)s into the type registry.
/// You need to call this macro and [`register_actions`] with all your relevant types on app startup for dogoap to function properly.
#[macro_export]
macro_rules! register_components {
    ($app:ident, [$($comp:ty),*]) => {
        $(
            $app.register_component_as::<dyn DatumComponent, $comp>();
        )*
    };
}

/// Registers [`ActionComponent`](crate::prelude::ActionComponent)s into the type registry.
/// You need to call this macro and [`register_components`] with all your relevant types on app startup for dogoap to function properly.
#[macro_export]
macro_rules! register_actions {
    ($app:ident, [$($comp:ty),*]) => {
        $(
            $app.register_component_as::<dyn ActionComponent, $comp>();
            $app.register_component_as::<dyn ActionRefTrait, ActionRef<$comp>>();
        )*
    };
}
