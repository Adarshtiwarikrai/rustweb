i am exploring rust and working software development skill and trying other protocol see this use tonic::{Request, Response, Status, transport::Server};
use std::pin::Pin;
use futures_util::Stream;
use async_stream::try_stream;

use hello_world::greeter_server::{Greeter, GreeterServer};
use hello_world::{AreaRequest, AreaResponse, AuthRequest, AuthResponse, HelloReply, HelloRequest,AllUser,NameRequest,NameResponse};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
pub mod hello_world {
    tonic::include_proto!("helloworld");
}

#[derive(Debug)]
pub struct MyGreeter {
    pool: PgPool,
}
type NameStream = Pin<Box<dyn Stream<Item = Result<NameResponse, Status>> + Send + 'static>>;
impl MyGreeter {}

#[tonic::async_trait]
impl Greeter for MyGreeter {
    async fn say_hello(
        &self,
        request: Request<HelloRequest>,
    ) -> Result<Response<HelloReply>, Status> {
        println!("Got a request: {:?}", request);

        let reply = HelloReply {
            message: format!("Hello {}!", "adarsh"),
        };
        
        Ok(Response::new(reply))
    }
    async fn area(&self, request: Request<AreaRequest>) -> Result<Response<AreaResponse>, Status> {
        println!("Got a request: {:?}", request);
        let area_request = request.into_inner();
        let reply = AreaResponse {
            area: area_request.length * area_request.breath,
            reply: format!("Hello {}!", "area"),
        };

        Ok(Response::new(reply))
    }
    async fn auth(&self, request: Request<AuthRequest>) -> Result<Response<AuthResponse>, Status> {
        println!("Got a request: {:?}", request);
        let auth_request = request.into_inner();

        let row: Vec<(String, String)> = sqlx::query_as("SELECT email, password FROM user_create")
            .fetch_all(&self.pool)
            .await
            .expect("Failed to Fetch");

        let mut alluser: Vec<hello_world::AllUser> = Vec::new();
        for i in row.iter(){
            let a=AllUser{
                email:i.0.clone(),
                password:i.1.clone()
            };

            alluser.push(a);
        }

        let reply = AuthResponse { user: alluser };

        Ok(Response::new(reply))
    }
     type nameStream = NameStream;
    async fn name (&self, request: Request<tonic::Streaming<NameRequest>>) -> Result<Response<Self::nameStream>, Status> {
        let mut stream=request.into_inner();
        let output=async_stream::try_stream!{
            while let Some(item)=stream.message().await? {
                 println!("Got request: {:?}", item);
                    let reply = NameResponse {
                        user_name: format!("Hello {}! Tiwari", item.user_first),
                    };
                    yield reply;
            }
        };

       Ok(Response::new(Box::pin(output) as Self::nameStream))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::1]:50051".parse()?;

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect("postgresql://neondb_owner:Bvk0KX3IxLlT@ep-young-violet-a5yinpzw-pooler.us-east-2.aws.neon.tech/neondb?sslmode=require&channel_binding=require").await.expect("Failed to connect to database");

    let greeter = MyGreeter { pool: pool.clone() };
    Server::builder()
        .add_service(GreeterServer::new(greeter))
        .serve(addr)
        .await?;

    Ok(())
}  and client use hello_world::greeter_client::GreeterClient;
use std::error::Error;
use hello_world::HelloRequest;
use hello_world::AreaRequest;
use hello_world::AuthRequest;
use hello_world::NameRequest;
pub mod hello_world {
    tonic::include_proto!("helloworld");
}
async fn message(client: &mut GreeterClient<tonic::transport::Channel>)->Result<(), Box<dyn std::error::Error>>{
    let stream=async_stream::stream!{
        let mut a:i32=0;
        while(true){
          a+=1;
        yield NameRequest {
            user_first: format!("Adarsh{}", a),
        };
        }
    };
    
    let response = client.name(tonic::Request::new(stream)).await?;
    println!("RESPONSE={:?}", response);
    let mut inbound = response.into_inner();

    while let Some(val) = inbound.message().await? {
        println!("result = {:?}", val.user_name);
    }

    
    Ok(())

}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = GreeterClient::connect("http://[::1]:50051").await?;

    let request = tonic::Request::new(HelloRequest {
        name: "Tonic".into(),
    });
    let request2 = tonic::Request::new(AreaRequest {
        length:4,
        breath:5
    });
    let request3 = tonic::Request::new(AuthRequest {
        length:4  
    });

    let response = client.say_hello(request).await?;
    let response2 = client.area(request2).await?;
    let response3 = client.auth(request3).await?;
    println!("RESPONSE={:?}", response3);
      message(&mut client).await?;

    Ok(())
} and other protocol use axum::extract::ws::Message as WsMessage;
use axum::extract::{WebSocketUpgrade, ws::WebSocket};
use axum::{
    Router,
    extract::State,
    routing::{delete, get, post},
    {
        Json,
        http::StatusCode,
        response::{IntoResponse, Response},
    },
};
use futures_util::{
    sink::SinkExt,
    stream::{SplitSink, SplitStream, StreamExt},
};
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::sync::Mutex;
use std::{collections::HashMap, hash::Hash, sync::Arc};
use tokio::sync::mpsc::Sender;
mod map;
mod user;

pub static MAP: Lazy<Mutex<HashMap<i32, Sender<WsMessage>>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));
pub static Rooms: Lazy<Mutex<HashMap<i32, Vec<Sender<WsMessage>>>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));
pub static USER_ID: Lazy<Mutex<i32>> = Lazy::new(|| Mutex::new(1));

#[derive(Clone)]
struct Appstate {
    pool: PgPool,
}
#[derive(Serialize, Deserialize)]
struct Message {
    email: String,
    password: String,
}
#[tokio::main]
async fn main() {
    println!("Hello, world!");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect("postgresql://neondb_owner:Bvk0KX3IxLlT@ep-young-violet-a5yinpzw-pooler.us-east-2.aws.neon.tech/neondb?sslmode=require&channel_binding=require").await.expect("Failed to connect to database");
    let appstate = Appstate { pool: pool.clone() };
    let row: Vec<(String, String)> = sqlx::query_as("SELECT email,password from user_create ")
        .fetch_all(&pool)
        .await
        .expect("Failed to Fetch");
    for i in row.iter() {
        println!("email: {}, password: {}", i.0, i.1);
    }
    let map: HashMap<i32, WebSocket> = HashMap::new();

    //println!("roleid: {}, rolecode: {}", row.0, row.1, );
    let app = Router::new()
        .route("/", get(today))
        .route("/", post(send))
        .route("/", delete(remove))
        .route("/ws", get(websocket))
        .route("/room", get(room))
        .with_state(appstate)
        .merge(user::app());
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
async fn today() -> Json<Value> {
    println!(
        "Today is {}",
        chrono::Local::now().format("%Y-%m-%d").to_string()
    );
    Json(json!({ "data": 42 }))
}
async fn send(State(state): State<Appstate>, Json(body): Json<Message>) -> Json<Value> {
    sqlx::query(" insert into user_create(email,password) values($1,$2) ")
        .bind(body.email)
        .bind(body.password)
        .execute(&state.pool)
        .await
        .expect("Failed to insert");

    Json(json!({ "data": 42 }))
}
async fn remove(State(state): State<Appstate>, Json(body): Json<Message>) -> Json<Value> {
    sqlx::query(" delete from  user_create where email=$1")
        .bind(body.email)
        .bind(body.password)
        .execute(&state.pool)
        .await
        .expect("Failed to insert");

    Json(json!({ "data": 42 }))
}

async fn websocket(ws: WebSocketUpgrade) -> Response {
    println!("{}", 1);
    ws.on_upgrade(|socket| handle_socket(socket))
}
async fn handle_socket(mut ws: WebSocket) {
    let (mut ws_tx, mut ws_rx) = ws.split();
    let (sender, mut receiver) = tokio::sync::mpsc::channel::<WsMessage>(10);

    println!("WebSocket connected");
    let assigned_id = {
        let mut user_id = USER_ID.lock().unwrap();
        *user_id += 1;
        *user_id
    };
    println!("Assigned ID: {}", assigned_id);
    MAP.lock().unwrap().insert(assigned_id, sender.clone());
    // Spawn a task to forward channel messages to the WebSocket
    tokio::spawn(async move {
        while let Some(message) = receiver.recv().await {
            println!("Sending message: {:?}", "hello");
            if ws_tx.send(message).await.is_err() {
                break;
            }
        }
    });
    while let Some(Ok(message)) = ws_rx.next().await {
        if let WsMessage::Text(payload) = message {
            match serde_json::from_str::<Value>(&payload) {
                Ok(json_value) => {
                    let aa: i32 = json_value
                        .get("id")
                        .and_then(|v| v.as_i64())
                        .unwrap_or_default() as i32;
                    println!("Received message: {}", aa);
                    let target_sender = {
                        let map = MAP.lock().unwrap();
                        map.get(&aa).cloned()
                    };

                    if let Some(sender) = target_sender {
                        let json_text = r#"{"msg":"Hello from server"}"#;
                        let _ = sender.send(WsMessage::Text(json_text.into())).await;
                    } else {
                        eprintln!("No sender found for user ID {}", aa);
                    }
                    println!("Parsed JSON: {:?}", json_value);
                }
                Err(err) => {
                    eprintln!("Failed to parse JSON: {}", err);
                }
            }
        }
    }
}

async fn room(ws: WebSocketUpgrade) -> Response {
    println!("{}", 1);
    ws.on_upgrade(|socket| room_handler(socket))
}
async fn room_handler(ws: WebSocket) {
    let (mut ws_send, mut ws_recv) = ws.split();
    let (sender, mut recevier) = tokio::sync::mpsc::channel::<WsMessage>(32);
    tokio::spawn(async move {
        while let Some(msg) = recevier.recv().await {
            println!("Sending message: {:?}", "hello");
            if ws_send.send(msg).await.is_err() {
                break;
            }
        }
    });
    while let Some(Ok(message)) = ws_recv.next().await {
        if let WsMessage::Text(payload) = message {
            match serde_json::from_str::<Value>(&payload) {
                Ok(json_value) => {
                    let aa = json_value
                        .get("type")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default();
                    println!("Received message: {}", aa);

                    if aa == "join" {
                        let bb = json_value
                            .get("id")
                            .and_then(|v| v.as_i64())
                            .unwrap_or_default() as i32;
                        let mut map = Rooms.lock().unwrap();
                        map.entry(bb.clone())
                            .or_insert(Vec::new())
                            .push(sender.clone());
                    } else {
                        let bb = json_value
                            .get("id")
                            .and_then(|v| v.as_i64())
                            .unwrap_or_default() as i32;
                        let arr = {
                            let map = Rooms.lock().unwrap();
                            map.get(&bb).cloned()
                        }; // 
                        if let Some(arr) = arr {
                            for i in arr {
                                let json_text = r#"{"msg":"Hello from server"}"#;
                                let _ = i.send(WsMessage::Text(json_text.into())).await;
                            }
                        } else {
                            println!("No sender found for user ID {}", aa);
                        }
                    }
                    println!("Parsed JSON: {:?}", json_value);
                }
                Err(err) => {
                    eprintln!("Failed to parse JSON: {}", err);
                }
            }
        }
    }
}  how would rate me knowledge on rust software developer and as code give me rating  where is grpc code here 