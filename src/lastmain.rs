// use axum::extract::ws::Message as WsMessage;
// use axum::extract::{WebSocketUpgrade, ws::WebSocket};
// use axum::{
//     Router,
//     extract::State,
//     routing::{delete, get, post},
//     {
//         Json,
//         http::StatusCode,
//         response::{IntoResponse, Response},
//     },
// };
// use futures_util::{
//     sink::SinkExt,
//     stream::{SplitSink, SplitStream, StreamExt},
// };
// use once_cell::sync::Lazy;
// use serde::{Deserialize, Serialize};
// use serde_json::{Value, json};
// use sqlx::PgPool;
// use sqlx::postgres::PgPoolOptions;
// use std::sync::Mutex;
// use std::{collections::HashMap, hash::Hash, sync::Arc};
// use tokio::sync::mpsc::Sender;
// mod map;
// mod user;

// pub static MAP: Lazy<Mutex<HashMap<i32, Sender<WsMessage>>>> =
//     Lazy::new(|| Mutex::new(HashMap::new()));
// pub static Rooms: Lazy<Mutex<HashMap<i32, Vec<Sender<WsMessage>>>>> =
//     Lazy::new(|| Mutex::new(HashMap::new()));
// pub static USER_ID: Lazy<Mutex<i32>> = Lazy::new(|| Mutex::new(1));

// #[derive(Clone)]
// struct Appstate {
//     pool: PgPool,
// }
// #[derive(Serialize, Deserialize)]
// struct Message {
//     email: String,
//     password: String,
// }
// #[tokio::main]
// async fn main() {
//     println!("Hello, world!");
//     let pool = PgPoolOptions::new()
//         .max_connections(5)
//         .connect("postgresql://neondb_owner:Bvk0KX3IxLlT@ep-young-violet-a5yinpzw-pooler.us-east-2.aws.neon.tech/neondb?sslmode=require&channel_binding=require").await.expect("Failed to connect to database");
//     let appstate = Appstate { pool: pool.clone() };
//     let row: Vec<(String, String)> = sqlx::query_as("SELECT email,password from user_create ")
//         .fetch_all(&pool)
//         .await
//         .expect("Failed to Fetch");
//     for i in row.iter() {
//         println!("email: {}, password: {}", i.0, i.1);
//     }
//     let map: HashMap<i32, WebSocket> = HashMap::new();

//     //println!("roleid: {}, rolecode: {}", row.0, row.1, );
//     let app = Router::new()
//         .route("/", get(today))
//         .route("/", post(send))
//         .route("/", delete(remove))
//         .route("/ws", get(websocket))
//         .route("/room", get(room))
//         .with_state(appstate)
//         .merge(user::app());
//     let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
//     axum::serve(listener, app).await.unwrap();
// }
// async fn today() -> Json<Value> {
//     println!(
//         "Today is {}",
//         chrono::Local::now().format("%Y-%m-%d").to_string()
//     );
//     Json(json!({ "data": 42 }))
// }
// async fn send(State(state): State<Appstate>, Json(body): Json<Message>) -> Json<Value> {
//     sqlx::query(" insert into user_create(email,password) values($1,$2) ")
//         .bind(body.email)
//         .bind(body.password)
//         .execute(&state.pool)
//         .await
//         .expect("Failed to insert");

//     Json(json!({ "data": 42 }))
// }
// async fn remove(State(state): State<Appstate>, Json(body): Json<Message>) -> Json<Value> {
//     sqlx::query(" delete from  user_create where email=$1")
//         .bind(body.email)
//         .bind(body.password)
//         .execute(&state.pool)
//         .await
//         .expect("Failed to insert");

//     Json(json!({ "data": 42 }))
// }

// async fn websocket(ws: WebSocketUpgrade) -> Response {
//     println!("{}", 1);
//     ws.on_upgrade(|socket| handle_socket(socket))
// }
// async fn handle_socket(mut ws: WebSocket) {
//     let (mut ws_tx, mut ws_rx) = ws.split();
//     let (sender, mut receiver) = tokio::sync::mpsc::channel::<WsMessage>(10);

//     println!("WebSocket connected");
//     let assigned_id = {
//         let mut user_id = USER_ID.lock().unwrap();
//         *user_id += 1;
//         *user_id
//     };
//     println!("Assigned ID: {}", assigned_id);
//     MAP.lock().unwrap().insert(assigned_id, sender.clone());
//     // Spawn a task to forward channel messages to the WebSocket
//     tokio::spawn(async move {
//         while let Some(message) = receiver.recv().await {
//             println!("Sending message: {:?}", "hello");
//             if ws_tx.send(message).await.is_err() {
//                 break;
//             }
//         }
//     });
//     while let Some(Ok(message)) = ws_rx.next().await {
//         if let WsMessage::Text(payload) = message {
//             match serde_json::from_str::<Value>(&payload) {
//                 Ok(json_value) => {
//                     let aa: i32 = json_value
//                         .get("id")
//                         .and_then(|v| v.as_i64())
//                         .unwrap_or_default() as i32;
//                     println!("Received message: {}", aa);
//                     let target_sender = {
//                         let map = MAP.lock().unwrap();
//                         map.get(&aa).cloned()
//                     };

//                     if let Some(sender) = target_sender {
//                         let json_text = r#"{"msg":"Hello from server"}"#;
//                         let _ = sender.send(WsMessage::Text(json_text.into())).await;
//                     } else {
//                         eprintln!("No sender found for user ID {}", aa);
//                     }
//                     println!("Parsed JSON: {:?}", json_value);
//                 }
//                 Err(err) => {
//                     eprintln!("Failed to parse JSON: {}", err);
//                 }
//             }
//         }
//     }
// }

// async fn room(ws: WebSocketUpgrade) -> Response {
//     println!("{}", 1);
//     ws.on_upgrade(|socket| room_handler(socket))
// }
// async fn room_handler(ws: WebSocket) {
//     let (mut ws_send, mut ws_recv) = ws.split();
//     let (sender, mut recevier) = tokio::sync::mpsc::channel::<WsMessage>(32);
//     tokio::spawn(async move {
//         while let Some(msg) = recevier.recv().await {
//             println!("Sending message: {:?}", "hello");
//             if ws_send.send(msg).await.is_err() {
//                 break;
//             }
//         }
//     });
//     while let Some(Ok(message)) = ws_recv.next().await {
//         if let WsMessage::Text(payload) = message {
//             match serde_json::from_str::<Value>(&payload) {
//                 Ok(json_value) => {
//                     let aa = json_value
//                         .get("type")
//                         .and_then(|v| v.as_str())
//                         .unwrap_or_default();
//                     println!("Received message: {}", aa);

//                     if aa == "join" {
//                         let bb = json_value
//                             .get("id")
//                             .and_then(|v| v.as_i64())
//                             .unwrap_or_default() as i32;
//                         let mut map = Rooms.lock().unwrap();
//                         map.entry(bb.clone())
//                             .or_insert(Vec::new())
//                             .push(sender.clone());
//                     } else {
//                         let bb = json_value
//                             .get("id")
//                             .and_then(|v| v.as_i64())
//                             .unwrap_or_default() as i32;
//                         let arr = {
//                             let map = Rooms.lock().unwrap();
//                             map.get(&bb).cloned()
//                         }; // 
//                         if let Some(arr) = arr {
//                             for i in arr {
//                                 let json_text = r#"{"msg":"Hello from server"}"#;
//                                 let _ = i.send(WsMessage::Text(json_text.into())).await;
//                             }
//                         } else {
//                             println!("No sender found for user ID {}", aa);
//                         }
//                     }
//                     println!("Parsed JSON: {:?}", json_value);
//                 }
//                 Err(err) => {
//                     eprintln!("Failed to parse JSON: {}", err);
//                 }
//             }
//         }
//     }
// }

//version 1
