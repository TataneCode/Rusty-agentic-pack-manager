pub mod composition;

pub mod domain {
    pub mod cli_profile;
    pub mod config {
        pub mod value_objects;
    }
    pub mod error;
    pub mod pack {
        pub mod entity;
        pub mod installed;
        pub mod plan;
        pub mod value_objects;
    }
}

pub mod application {
    pub mod cli_profile;
    pub mod config {
        pub mod dto;
        pub mod service;
        pub mod traits;
    }
    pub mod error;
    pub mod pack {
        pub mod dto;
        pub mod service;
        pub mod traits;
    }
    pub mod pack_admin {
        pub mod dto;
        pub mod service;
        pub mod traits;
    }
    pub mod pack_view {
        pub mod dto;
        pub mod service;
        pub mod traits;
    }
    pub mod explorer {
        pub mod dto;
        pub mod service;
        pub mod traits;
    }
    pub mod library {
        pub mod traits;
    }
}

pub mod infrastructure {
    pub mod cli_profile;
    pub mod config {
        pub mod fs_config;
    }
    pub mod pack {
        pub mod scan;

        pub mod content;
        pub mod index;
        pub mod loader;
        pub mod writer;
    }
    pub mod filesystem {
        pub mod explorer;
        pub mod library;
    }
}

pub mod presentation {
    pub mod cli;
    pub mod tui {
        pub mod app;
        pub mod common;
        pub mod event;
        pub mod router;
        pub mod split_view;
        pub mod viewer;
    }
}
