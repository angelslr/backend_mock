use axum::extract::Path;
use axum::routing::{delete, get, post, put};
use axum::{Json, Router, extract::Query, http::StatusCode};
use chrono::{DateTime, Local, Utc};
use lazy_static::lazy_static;
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::RwLock;
use tower_http::cors::CorsLayer;

lazy_static! {
    static ref ALL_USERS: RwLock<Vec<User>> = RwLock::new(generate_users(5040));
    static ref ALL_RAZONES_SOCIALES: RwLock<Vec<RazonSocial>> =
        RwLock::new(generate_razones_sociales(341));
}

fn generate_users(count: usize) -> Vec<User> {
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

#[tokio::main]
async fn main() {
    let _ = &*ALL_USERS;
    let _ = &*ALL_RAZONES_SOCIALES;

    let cors = CorsLayer::new()
        .allow_origin(tower_http::cors::Any)
        .allow_methods(tower_http::cors::Any)
        .allow_headers(tower_http::cors::Any);

    let app = Router::new()
        .route("/app/translations/active-version", get(active_version))
        .route("/app/translations", get(get_translations))
        .route("/api/v1/app-users/active", get(get_active_user))
        .route("/api/v1/app-users", get(get_users).post(create_user))
        .route(
            "/api/v1/app-users/:id",
            put(update_user).delete(delete_user),
        )
        .route("/api/v1/profiles/active", get(get_user_profiles))
        .route("/api/v1/razones-sociales", get(get_razones_sociales))
        .layer(cors);
    println!("🚀 Servidor corriendo en http://localhost:3000");

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn active_version() -> Json<Value> {
    let timestamp = Local::now().format("%d-%m-%Y %H:%M:%S").to_string();

    Json(json!({
        "code": 0,
        "resultado": {
            "status": "ok",
            "codigo": 0,
            "timestamp": timestamp,
            "version": "4.0",
            "debugMessage": null
        }
    }))
}

#[derive(Deserialize)]
struct TranslationParams {
    #[serde(rename = "languageCode")]
    language_code: String,
}

async fn get_translations(Query(params): Query<TranslationParams>) -> Json<Value> {
    let translations = match params.language_code.as_str() {
        "es" => get_spanish_data(),
        "en" => get_english_data(),
        _ => get_spanish_data(),
    };

    Json(json!({
        "code": 0,
        "resultado": {
            "translations": translations
        }
    }))
}

fn get_spanish_data() -> HashMap<&'static str, &'static str> {
    HashMap::from([
        ("profile.secondLastName", "Apellido Materno"),
        (
            "chat.attachments.sendImageError",
            "Error al enviar la imagen",
        ),
        ("chat.attachments.locationSent", "Ubicación enviada"),
        (
            "login.messages.enterValidUsername",
            "Ingrese un usuario válido",
        ),
        (
            "chat.attachments.cameraPermissionNeeded",
            "Se necesita permiso para acceder a la cámara o galería",
        ),
        ("general.notAvailable", "N/A"),
        ("profile.birthDate", "Fecha de Nacimiento"),
        ("login.password", "Contraseña"),
        ("profile.name", "Nombre(s)"),
        ("chat.attachments.chooseOption", "Elige una opción"),
        ("login.username", "Nombre de usuario"),
        ("chat.attachments.cancelImage", "Cancelar imagen"),
        (
            "login.messages.enterRequiredFields",
            "Ingrese el campo obligatorio",
        ),
        ("chat.writeMessage", "Escribe tu mensaje"),
        ("chat.chatTitle", "Chats"),
        ("general.camera", "Cámara"),
        (
            "chat.attachments.imageReadyToSend",
            "Imagen lista para enviar",
        ),
        ("login.loginTitle", "Ingresar"),
        ("general.user", "Usuario"),
        ("profile.address", "Domicilio"),
        ("chat.noConnection", "No hay conexión a internet"),
        ("general.location", "Ubicación"),
        (
            "login.messages.enterValidPassword",
            "Ingrese una contraseña válida",
        ),
        (
            "profile.errorLoadingProfileData",
            "Error al cargar los datos del perfil",
        ),
        ("profile.lastName", "Apellido Paterno"),
        ("profile.gender", "Géneroooo"),
        ("chat.attachments.selectImage", "Seleccionar imagen"),
        (
            "backendMessages.INVALID_CREDENTIALS",
            "Ingrese una contraseña válida",
        ),
        ("language.english", "Inglés"),
        ("language.selectLanguage", "Seleccionar Idioma"),
        (
            "chat.messageLoadError",
            "Hubo un error al cargar los mensajes",
        ),
        (
            "chat.attachments.locationPermissionDenied",
            "Permiso de ubicación denegado",
        ),
        ("general.gallery", "Galería"),
        ("profile.profileTitle", "Perfil"),
        ("chat.attachments.takePhoto", "Tomar Foto"),
        ("general.cancel", "Cancelar"),
        (
            "login.noAuthorization",
            "No tiene autorización para acceder aquí",
        ),
        (
            "chat.attachments.imageSizeError",
            "El tamaño de la imagen no debe exceder los 20MB",
        ),
        ("profile.deviceUniqueId", "ID Dispositivo"),
        ("login.loginButton", "Iniciar Sesión"),
        ("profile.logout", "Cerrar Sesión"),
        ("login.networkError", "Error de conexión"),
        ("profile.loadingProfileData", "Cargando datos del perfil..."),
        ("language.spanish", "Español"),
    ])
}

fn get_english_data() -> HashMap<&'static str, &'static str> {
    HashMap::from([
        ("profile.secondLastName", "Second Last Name"),
        ("chat.attachments.sendImageError", "Error sending the image"),
        ("chat.attachments.locationSent", "Location sent"),
        (
            "login.messages.enterValidUsername",
            "Enter a valid username",
        ),
        (
            "chat.attachments.cameraPermissionNeeded",
            "Permission needed to access camera or gallery",
        ),
        ("general.notAvailable", "N/A"),
        ("profile.birthDate", "Birth Date"),
        ("login.password", "Password"),
        ("profile.name", "Name(s)"),
        ("chat.attachments.chooseOption", "Choose an Option"),
        ("login.username", "Username"),
        ("chat.attachments.cancelImage", "Cancel image"),
        (
            "login.messages.enterRequiredFields",
            "Enter required fields",
        ),
        ("chat.writeMessage", "Write your message"),
        ("chat.chatTitle", "Chats"),
        ("general.camera", "Camera"),
        ("chat.attachments.imageReadyToSend", "Image ready to send"),
        ("login.loginTitle", "Login"),
        ("general.user", "User"),
        ("profile.address", "Address"),
        ("chat.noConnection", "No internet connection"),
        ("general.location", "Location"),
        (
            "login.messages.enterValidPassword",
            "Enter a valid password",
        ),
        (
            "profile.errorLoadingProfileData",
            "Error loading profile data",
        ),
        ("profile.lastName", "Last Name"),
        ("profile.gender", "Gender"),
        ("chat.attachments.selectImage", "Select Image"),
        (
            "backendMessages.INVALID_CREDENTIALS",
            "Enter a valid password",
        ),
        ("language.english", "English"),
        ("language.selectLanguage", "Select Language"),
        ("chat.messageLoadError", "Error loading messages"),
        (
            "chat.attachments.locationPermissionDenied",
            "Location permission denied",
        ),
        ("general.gallery", "Gallery"),
        ("profile.profileTitle", "Profile"),
        ("chat.attachments.takePhoto", "Take Photo"),
        ("general.cancel", "Cancel"),
        (
            "login.noAuthorization",
            "You do not have authorization to access here",
        ),
        (
            "chat.attachments.imageSizeError",
            "The image size must not exceed 20MB",
        ),
        ("profile.deviceUniqueId", "Device ID"),
        ("login.loginButton", "Login"),
        ("profile.logout", "Log Out"),
        ("login.networkError", "Network error"),
        ("profile.loadingProfileData", "Loading profile data..."),
        ("language.spanish", "Spanish"),
    ])
}

#[derive(Serialize, Deserialize, Clone)]
struct Profile {
    id: i32,
    name: String,
}

#[derive(Serialize, Deserialize, Clone)]
struct User {
    #[serde(rename = "idUser")]
    id_user: String,
    name: String,
    #[serde(rename = "middleName")]
    middle_name: String,
    #[serde(rename = "lastName")]
    last_name: String,
    email: String,
    alias: String,
    #[serde(rename = "avatarRoute")]
    avatar_route: String,
    #[serde(rename = "phoneNumber")]
    phone_number: String,
    #[serde(rename = "temporalPass")]
    temporal_pass: bool,
    #[serde(rename = "temporalPassDate")]
    temporal_pass_date: DateTime<Utc>,
    #[serde(rename = "acceptTerm")]
    accept_term: bool,
    #[serde(rename = "acceptTermDate")]
    accept_term_date: DateTime<Utc>,
    #[serde(rename = "failedAttempt")]
    failed_attempt: i32,
    block: bool,
    profile: Profile,
    #[serde(rename = "acceptTelephony")]
    accept_telephony: bool,
    #[serde(rename = "agentId")]
    agent_id: i32,
    #[serde(rename = "carbyneExtension")]
    carbyne_extension: String,
    #[serde(rename = "allowCopyPrint")]
    allow_copy_print: bool,
    active: bool,
}

async fn get_active_user() -> Result<Json<Vec<User>>, StatusCode> {
    let users_guard = ALL_USERS
        .read()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    // Ahora simplemente devuelve los primeros 55 usuarios de la memoria
    let users: Vec<User> = users_guard.iter().take(55).cloned().collect();
    Ok(Json(users))
}

#[derive(Deserialize)]
struct PaginationParams {
    #[serde(default = "default_page")]
    page: usize,
    #[serde(default = "default_size")]
    size: usize,
    #[serde(default = "default_sort_by")]
    #[serde(rename = "sortBy")]
    sort_by: String,
    #[serde(default = "default_direction")]
    direction: String,
}

fn default_page() -> usize {
    0
}
fn default_size() -> usize {
    10
}
fn default_sort_by() -> String {
    "idUser".to_string()
}
fn default_direction() -> String {
    "asc".to_string()
}

#[derive(Serialize)]
struct Sort {
    sorted: bool,
    unsorted: bool,
    empty: bool,
}

#[derive(Serialize)]
struct Pageable {
    paged: bool,
    #[serde(rename = "pageNumber")]
    page_number: usize,
    #[serde(rename = "pageSize")]
    page_size: usize,
    unpaged: bool,
    offset: usize,
    sort: Sort,
}

#[derive(Serialize)]
struct PageResponse {
    #[serde(rename = "totalElements")]
    total_elements: usize,
    #[serde(rename = "totalPages")]
    total_pages: usize,
    pageable: Pageable,
    size: usize,
    content: Vec<User>,
    number: usize,
    sort: Sort,
    #[serde(rename = "numberOfElements")]
    number_of_elements: usize,
    first: bool,
    last: bool,
    empty: bool,
}

async fn get_users(
    Query(params): Query<PaginationParams>,
) -> Result<Json<PageResponse>, StatusCode> {
    let users_guard = ALL_USERS
        .read()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    // Clonar todos los usuarios de la memoria
    let mut all_users = users_guard.clone();

    // Ordenar según parámetros
    match params.sort_by.as_str() {
        "idUser" => {
            if params.direction == "desc" {
                all_users.sort_by(|a, b| b.id_user.cmp(&a.id_user));
            } else {
                all_users.sort_by(|a, b| a.id_user.cmp(&b.id_user));
            }
        }
        "name" => {
            if params.direction == "desc" {
                all_users.sort_by(|a, b| b.name.cmp(&a.name));
            } else {
                all_users.sort_by(|a, b| a.name.cmp(&b.name));
            }
        }
        "email" => {
            if params.direction == "desc" {
                all_users.sort_by(|a, b| b.email.cmp(&a.email));
            } else {
                all_users.sort_by(|a, b| a.email.cmp(&b.email));
            }
        }
        _ => {
            all_users.sort_by(|a, b| a.id_user.cmp(&b.id_user));
        }
    }

    // Calcular paginación
    let total_elements = all_users.len();
    let total_pages = (total_elements + params.size - 1) / params.size;
    let start = params.page * params.size;
    let end = std::cmp::min(start + params.size, total_elements);

    let content = if start < total_elements {
        all_users[start..end].to_vec()
    } else {
        Vec::new()
    };

    let number_of_elements = content.len();
    let is_first = params.page == 0;
    let is_last = params.page >= total_pages.saturating_sub(1);
    let is_empty = content.is_empty();

    let response = PageResponse {
        total_elements,
        total_pages,
        pageable: Pageable {
            paged: true,
            page_number: params.page,
            page_size: params.size,
            unpaged: false,
            offset: start,
            sort: Sort {
                sorted: !params.sort_by.is_empty(),
                unsorted: params.sort_by.is_empty(),
                empty: params.sort_by.is_empty(),
            },
        },
        size: params.size,
        content,
        number: params.page,
        sort: Sort {
            sorted: !params.sort_by.is_empty(),
            unsorted: params.sort_by.is_empty(),
            empty: params.sort_by.is_empty(),
        },
        number_of_elements,
        first: is_first,
        last: is_last,
        empty: is_empty,
    };

    Ok(Json(response))
}

#[derive(Deserialize)]
struct UpdateUserPayload {
    name: Option<String>,
    #[serde(rename = "middleName")]
    middle_name: Option<String>,
    #[serde(rename = "lastName")]
    last_name: Option<String>,
    email: Option<String>,
    alias: Option<String>,
    #[serde(rename = "avatarRoute")]
    avatar_route: Option<String>,
    #[serde(rename = "phoneNumber")]
    phone_number: Option<String>,
    profile: Profile, // Recibimos ID, pero actualizamos el objeto Profile
    #[serde(rename = "acceptTelephony")]
    accept_telephony: Option<bool>,
    #[serde(rename = "agentId")]
    agent_id: Option<i32>,
    #[serde(rename = "carbyneExtension")]
    carbyne_extension: Option<String>,
    #[serde(rename = "allowCopyPrint")]
    allow_copy_print: Option<bool>,
    block: Option<bool>,
    active: Option<bool>,
}

async fn update_user(
    Path(id): Path<String>,
    Json(payload): Json<UpdateUserPayload>,
) -> Result<Json<User>, StatusCode> {
    // 1. Obtenemos acceso de escritura al vector global
    let mut users = ALL_USERS
        .write()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // 2. Buscamos el usuario por su ID
    if let Some(user) = users.iter_mut().find(|u| u.id_user == id) {
        // 3. Actualizamos campos si vienen en el payload (no son None)
        if let Some(val) = payload.name {
            user.name = val;
        }
        if let Some(val) = payload.middle_name {
            user.middle_name = val;
        }
        if let Some(val) = payload.last_name {
            user.last_name = val;
        }
        if let Some(val) = payload.email {
            user.email = val;
        }
        if let Some(val) = payload.alias {
            user.alias = val;
        }
        if let Some(val) = payload.avatar_route {
            user.avatar_route = val;
        }
        if let Some(val) = payload.phone_number {
            user.phone_number = val;
        }
        if let Some(val) = payload.accept_telephony {
            user.accept_telephony = val;
        }
        if let Some(val) = payload.agent_id {
            user.agent_id = val;
        }
        if let Some(val) = payload.carbyne_extension {
            user.carbyne_extension = val;
        }
        if let Some(val) = payload.allow_copy_print {
            user.allow_copy_print = val;
        }
        if let Some(val) = payload.block {
            user.block = val;
        }
        if let Some(val) = payload.active {
            user.active = val;
        }

        // Lógica especial para el Perfil

        let profile_name = match payload.profile.id {
            1 => "Administrador",
            2 => "Usuario",
            3 => "Supervisor",
            4 => "Operador",
            _ => "Desconocido",
        };
        user.profile = Profile {
            id: payload.profile.id,
            name: profile_name.to_string(),
        };

        // 4. Retornamos el usuario actualizado
        Ok(Json(user.clone()))
    } else {
        // Si no se encuentra el ID
        Err(StatusCode::NOT_FOUND)
    }
}

#[derive(Deserialize)]
struct CreateUserPayload {
    #[serde(rename = "idUser")]
    id_user: String,
    name: String,
    #[serde(rename = "middleName")]
    middle_name: String,
    #[serde(rename = "lastName")]
    last_name: String,
    email: String,
    password: Option<String>,
    alias: String,
    profile: Profile,

    // --- Campos Opcionales ---
    #[serde(rename = "avatarRoute")]
    avatar_route: Option<String>,

    #[serde(rename = "phoneNumber")]
    phone_number: Option<String>,

    #[serde(rename = "idProfile")]
    id_profile: Option<i32>,

    #[serde(rename = "acceptTelephony")]
    accept_telephony: Option<bool>,

    #[serde(rename = "agentId")]
    agent_id: Option<i32>,

    #[serde(rename = "carbyneExtension")]
    carbyne_extension: Option<String>,

    #[serde(rename = "allowCopyPrint")]
    allow_copy_print: Option<bool>,

    #[serde(rename = "extensionPassword")]
    extension_password: Option<String>,
}

async fn create_user(Json(payload): Json<CreateUserPayload>) -> Result<Json<User>, StatusCode> {
    // 1. Obtenemos el lock de escritura
    let mut users = ALL_USERS
        .write()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // (Opcional) Verificar si el ID ya existe para no duplicar
    if users.iter().any(|u| u.id_user == payload.id_user) {
        // Podrías retornar un error 409 Conflict aquí
        return Err(StatusCode::CONFLICT);
    }

    // 2. Mapeamos el ID del perfil al objeto Profile (hardcodeado por ahora)
    let profile_name = match payload.id_profile {
        Some(1) => "Administrador",
        Some(2) => "Usuario",
        Some(3) => "Supervisor",
        Some(4) => "Operador",
        _ => "Desconocido",
    };

    //Show the whole payload for debugging
    //println!("📥 Payload recibido para crear usuario: {:?}", payload);

    // 3. Construimos el usuario completo con valores por defecto
    let new_user = User {
        id_user: payload.id_user,
        name: payload.name,
        middle_name: payload.middle_name,
        last_name: payload.last_name,
        email: payload.email,
        alias: payload.alias,
        avatar_route: payload
            .avatar_route
            .unwrap_or_else(|| "default_avatar.jpg".to_string()),
        phone_number: payload
            .phone_number
            .unwrap_or_else(|| "0000000000".to_string()),

        // Valores por defecto según tu ejemplo de respuesta
        temporal_pass: true,
        temporal_pass_date: Utc::now(),
        accept_term: true,
        accept_term_date: Utc::now(),
        failed_attempt: 0,
        block: false,
        active: true,
        profile: Profile {
            id: payload.profile.id,
            name: payload.profile.name.to_string(),
        },
        accept_telephony: payload.accept_telephony.unwrap_or(false),
        agent_id: payload.agent_id.unwrap_or(0),
        carbyne_extension: payload
            .carbyne_extension
            .unwrap_or_else(|| "default_extension".to_string()),
        allow_copy_print: payload.allow_copy_print.unwrap_or(false),
    };

    // 4. Guardamos en memoria
    users.push(new_user.clone());

    // 5. Devolvemos el usuario creado
    Ok(Json(new_user))
}

async fn delete_user(Path(id): Path<String>) -> Result<(StatusCode, Json<Value>), StatusCode> {
    // 1. Obtenemos acceso de escritura al vector global
    let mut users = ALL_USERS
        .write()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // 2. Buscamos el índice (posición) del usuario en el vector
    if let Some(index) = users.iter().position(|u| u.id_user == id) {
        // 3. Lo eliminamos del vector
        users.remove(index);

        // 4. Devolvemos un 200 OK con un mensaje JSON confirmando la acción
        Ok((
            StatusCode::OK,
            Json(json!({
                "status": "success",
                "message": format!("Usuario con ID {} eliminado correctamente", id)
            })),
        ))
    } else {
        // Si no se encuentra el ID, devolvemos un 404 Not Found
        Err(StatusCode::NOT_FOUND)
    }
}

async fn get_user_profiles() -> Json<Value> {
    Json(json!([
    {
      "id": 1,
      "name": "Administrador",
      "description": "Perfil con acceso total al sistema",
      "image": "string",
      "idEntityResponsible": 0,
      "urlRedirect": "string",
      "showAllEmergencies": true,
      "active": true
    },
    {
      "id": 2,
      "name": "Usuario",
      "description": "Perfil con acceso limitado al sistema",
      "image": "string",
      "idEntityResponsible": 0,
      "urlRedirect": "string",
      "showAllEmergencies": true,
      "active": true
    },
    {
      "id": 3,
      "name": "Supervisor",
      "description": "Perfil con acceso a supervisar operaciones",
      "image": "string",
      "idEntityResponsible": 0,
      "urlRedirect": "string",
      "showAllEmergencies": true,
      "active": true
    }
      ]))
}

// Estructura para Razón Social
#[derive(Serialize, Deserialize, Clone)]
struct RazonSocial {
    id: i32,
    #[serde(rename = "razonSocial")]
    razon_social: String,
    #[serde(rename = "nombreComercial")]
    nombre_comercial: String,
    rfc: String,
    descripcion: String,
    #[serde(rename = "contactoEmail")]
    contacto_email: String,
    #[serde(rename = "contactoTelefono")]
    contacto_telefono: String,
    active: bool,
}

// Respuesta paginada para Razones Sociales
#[derive(Serialize)]
struct RazonSocialPageResponse {
    #[serde(rename = "totalElements")]
    total_elements: usize,
    #[serde(rename = "totalPages")]
    total_pages: usize,
    pageable: Pageable,
    size: usize,
    content: Vec<RazonSocial>,
    number: usize,
    sort: Sort,
    #[serde(rename = "numberOfElements")]
    number_of_elements: usize,
    first: bool,
    last: bool,
    empty: bool,
}

// Función para generar razones sociales aleatorias
fn generate_razones_sociales(count: usize) -> Vec<RazonSocial> {
    let mut rng = rand::thread_rng();

    let tipos_empresa = vec![
        "S.A. de C.V.",
        "S. de R.L.",
        "S.C.",
        "S.A.",
        "S.P.R. de R.L.",
    ];
    let sectores = vec![
        "Tecnología",
        "Construcción",
        "Alimentos",
        "Servicios",
        "Manufactura",
        "Comercio",
        "Consultoría",
        "Logística",
        "Textil",
        "Automotriz",
    ];
    let nombres_comerciales = vec![
        "TechCorp",
        "BuildPro",
        "FoodMax",
        "ServPlus",
        "ManufactX",
        "ComercialMX",
        "ConsultGroup",
        "LogiExpress",
        "TextilPro",
        "AutoParts",
    ];

    let mut razones_sociales = Vec::new();

    println!("🔄 Generando {} razones sociales en memoria...", count);

    for i in 0..count {
        let nombre = nombres_comerciales[rng.gen_range(0..nombres_comerciales.len())];
        let sector = sectores[rng.gen_range(0..sectores.len())];
        let tipo = tipos_empresa[rng.gen_range(0..tipos_empresa.len())];

        // Generar RFC realista (13 caracteres)
        let rfc = format!(
            "{}{}{}",
            (b'A' + rng.gen_range(0..26)) as char,
            (b'A' + rng.gen_range(0..26)) as char,
            format!("{:011}", rng.gen_range(100000000..999999999))
        );

        let razon_social = RazonSocial {
            id: (i + 1) as i32,
            razon_social: format!("{} {} {}", nombre, sector, tipo),
            nombre_comercial: nombre.to_string(),
            rfc: rfc[..13].to_string(),
            descripcion: format!(
                "Empresa especializada en {} con presencia nacional",
                sector.to_lowercase()
            ),
            contacto_email: format!("contacto@{}.com.mx", nombre.to_lowercase()),
            contacto_telefono: format!(
                "+52 55 {} {}",
                rng.gen_range(1000..9999),
                rng.gen_range(1000..9999)
            ),
            active: rng.gen_bool(0.9),
        };

        razones_sociales.push(razon_social);
    }

    println!(
        "✅ {} razones sociales generadas exitosamente",
        razones_sociales.len()
    );
    razones_sociales
}

// Endpoint GET para razones sociales paginado
async fn get_razones_sociales(
    Query(params): Query<PaginationParams>,
) -> Result<Json<RazonSocialPageResponse>, StatusCode> {
    let razones_guard = ALL_RAZONES_SOCIALES
        .read()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Clonar todas las razones sociales de la memoria
    let mut all_razones = razones_guard.clone();

    // Ordenar según parámetros
    match params.sort_by.as_str() {
        "id" => {
            if params.direction == "desc" {
                all_razones.sort_by(|a, b| b.id.cmp(&a.id));
            } else {
                all_razones.sort_by(|a, b| a.id.cmp(&b.id));
            }
        }
        "razonSocial" => {
            if params.direction == "desc" {
                all_razones.sort_by(|a, b| b.razon_social.cmp(&a.razon_social));
            } else {
                all_razones.sort_by(|a, b| a.razon_social.cmp(&b.razon_social));
            }
        }
        "nombreComercial" => {
            if params.direction == "desc" {
                all_razones.sort_by(|a, b| b.nombre_comercial.cmp(&a.nombre_comercial));
            } else {
                all_razones.sort_by(|a, b| a.nombre_comercial.cmp(&b.nombre_comercial));
            }
        }
        "rfc" => {
            if params.direction == "desc" {
                all_razones.sort_by(|a, b| b.rfc.cmp(&a.rfc));
            } else {
                all_razones.sort_by(|a, b| a.rfc.cmp(&b.rfc));
            }
        }
        _ => {
            all_razones.sort_by(|a, b| a.id.cmp(&b.id));
        }
    }

    // Calcular paginación
    let total_elements = all_razones.len();
    let total_pages = (total_elements + params.size - 1) / params.size;
    let start = params.page * params.size;
    let end = std::cmp::min(start + params.size, total_elements);

    let content = if start < total_elements {
        all_razones[start..end].to_vec()
    } else {
        Vec::new()
    };

    let number_of_elements = content.len();
    let is_first = params.page == 0;
    let is_last = params.page >= total_pages.saturating_sub(1);
    let is_empty = content.is_empty();

    let response = RazonSocialPageResponse {
        total_elements,
        total_pages,
        pageable: Pageable {
            paged: true,
            page_number: params.page,
            page_size: params.size,
            unpaged: false,
            offset: start,
            sort: Sort {
                sorted: !params.sort_by.is_empty(),
                unsorted: params.sort_by.is_empty(),
                empty: params.sort_by.is_empty(),
            },
        },
        size: params.size,
        content,
        number: params.page,
        sort: Sort {
            sorted: !params.sort_by.is_empty(),
            unsorted: params.sort_by.is_empty(),
            empty: params.sort_by.is_empty(),
        },
        number_of_elements,
        first: is_first,
        last: is_last,
        empty: is_empty,
    };

    Ok(Json(response))
}
