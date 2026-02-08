#[macro_export]
macro_rules! gray {
    ( w: $w:expr, h: $h:expr => $($code:tt)* ) => {
        {
            // Create a new context and run the code within its scope
            let (mut ctx, _) = $crate::Context::scoped($crate::Context::new($w, $h), || {
                $($code)*
            });
            ctx.build();
            let buf = ctx.screen_buffer();
            buf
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
            
            $crate::Context::with_current(|ctx| ctx.begin_div(cfg));
            $children
            $crate::Context::with_current(|ctx| ctx.end_div());
        }
    };

    ( $($k:ident : $v:expr),* $(,)? ) => {
        {
            let cfg = $crate::types::config::DivConfig { 
                $($k: $v.into()),*, 
                ..Default::default() 
            };
            $crate::Context::with_current(|ctx| {
                ctx.begin_div(cfg);
                ctx.end_div();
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
            $crate::Context::with_current(|ctx| ctx.label(cfg));
        }
    };
    ( $($k:ident : $v:expr),* $(,)? ) => {
        {
            let cfg = $crate::types::config::LabelConfig { 
                $($k: $v.into()),*, 
                ..Default::default() 
            };
            $crate::Context::with_current(|ctx| ctx.label(cfg));
        }
    };
}
