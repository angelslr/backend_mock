use std::sync::RwLock;
use lazy_static::lazy_static;
use crate::models::user::{User, Profile};

pub mod db_module {
lazy_static! {
    pub static ref ALL_USERS: RwLock<Vec<User>> = RwLock::new(generate_users(5040));
    pub static ref ALL_RAZONES_SOCIALES: RwLock<Vec<RazonSocial>> =
        RwLock::new(generate_razones_sociales(341));
}

pub fn generate_users(count: usize) -> Vec<User> {
    let mut rng = rand::thread_rng();

    let names = vec![
        "Juan", "María", "Carlos", "Ana", "Pedro", "Lucía", "Diego", "Carmen", "Luis", "Isabel",
    ];
    let middle_names = vec![
        "Pérez",
        "González",
        "Rodríguez",
        "López",
        "Martínez",
        "Sánchez",
        "Ramírez",
        "Cruz",
    ];
    let last_names = vec![
        "García",
        "Fernández",
        "Ramírez",
        "Torres",
        "Flores",
        "Rivera",
        "Morales",
        "Jiménez",
    ];
    let profiles = vec![
        Profile {
            id: 1,
            name: "Administrador".to_string(),
        },
        Profile {
            id: 2,
            name: "Usuario".to_string(),
        },
        Profile {
            id: 3,
            name: "Supervisor".to_string(),
        },
        Profile {
            id: 4,
            name: "Operador".to_string(),
        },
    ];

    let mut users = Vec::new();

    println!("🔄 Generando {} usuarios en memoria...", count);

    for i in 0..count {
        let name = names[rng.gen_range(0..names.len())];
        let middle_name = middle_names[rng.gen_range(0..middle_names.len())];
        let last_name = last_names[rng.gen_range(0..last_names.len())];
        let alias = format!("{}{}", name.to_lowercase(), rng.gen_range(100..999));

        let user = User {
            id_user: format!("user{:03}", i + 1),
            name: name.to_string(),
            middle_name: middle_name.to_string(),
            last_name: last_name.to_string(),
            email: format!(
                "{}.{}{}@example.com",
                name.to_lowercase(),
                last_name.to_lowercase(),
                i
            ),
            alias: alias.clone(),
            avatar_route: format!("/avatars/{}.jpg", alias),
            phone_number: format!("555{:07}", rng.gen_range(1000000..9999999)),
            temporal_pass: rng.gen_bool(0.3),
            temporal_pass_date: Utc::now(),
            accept_term: rng.gen_bool(0.9),
            accept_term_date: Utc::now(),
            failed_attempt: rng.gen_range(0..3),
            block: rng.gen_bool(0.1),
            profile: profiles[rng.gen_range(0..profiles.len())].clone(),
            accept_telephony: rng.gen_bool(0.7),
            agent_id: rng.gen_range(0..100),
            carbyne_extension: format!("ext{}", rng.gen_range(1000..9999)),
            allow_copy_print: rng.gen_bool(0.8),
            active: rng.gen_bool(0.9),
        };

        users.push(user);
    }

    println!("✅ {} usuarios generados exitosamente", users.len());
    users
}

}