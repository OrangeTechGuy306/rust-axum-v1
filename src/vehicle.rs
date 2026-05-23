use axum::{Json, debug_handler};
use serde::Serialize;
#[derive(Serialize)]
pub struct Vehicle {
    manufacturer: String,
    model: String,
    year: u32,
    id: Option<String>,
}


#[debug_handler]
pub async fn get_vehicle() -> Json<Vehicle> {
    println!("Get Vehicle called!");
    Json(Vehicle {
        manufacturer: "Dodge".to_string(),
        model: "RAM 1500".to_string(),
        year: 2021,
        id: Some(uuid::Uuid::new_v4().to_string()),
    })
}

pub async fn post_vehicle(Json(mut v): Json<Vehicle>) -> Json<Vehicle> {
    println!("Manufacturer: {0}, model: {1}, year: {2}", v.manufacturer, v.model, v.year);
    v.id = Some(uuid::Uuid::new_v4().to_string());
    Json::from(v)

}