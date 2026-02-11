#[macro_export]
macro_rules! gray {
    ( w: $w:expr, h: $h:expr => $($code:tt)* ) => {
        {
            // Create a new context and run the code within its scope
            let (mut layout, _) = $crate::Layout::scoped($crate::Layout::new($w, $h), || {
                $($code)*
            });
            layout.build();
            layout
        }
    };
}

#[macro_export]
macro_rules! div {
    ( $($k:ident : $v:expr),* $(,)? => $children:block ) => {
        {
            let cfg = $crate::types::config::DivConfig { 
                $($k: $v.into()),*, 
                ..Default::default() 
            };
            
            $crate::Layout::with_current(|layout| layout.begin_div(cfg));
            $children
            $crate::Layout::with_current(|layout| layout.end_div());
        }
    };

    ( $($k:ident : $v:expr),* $(,)? ) => {
        {
            let cfg = $crate::types::config::DivConfig { 
                $($k: $v.into()),*, 
                ..Default::default() 
            };
            $crate::Layout::with_current(|layout| {
                layout.begin_div(cfg);
                layout.end_div();
            });
        }
    };
}

#[macro_export]
macro_rules! label {
    ( $text:expr ) => {
        {
            let cfg = $crate::types::config::LabelConfig {
                text: $text.into(),
                ..Default::default()
            };
            $crate::Layout::with_current(|layout| layout.label(cfg));
        }
    };
    ( $($k:ident : $v:expr),* $(,)? ) => {
        {
            let cfg = $crate::types::config::LabelConfig { 
                $($k: $v.into()),*, 
                ..Default::default() 
            };
            $crate::Layout::with_current(|layout| layout.label(cfg));
        }
    };
}
