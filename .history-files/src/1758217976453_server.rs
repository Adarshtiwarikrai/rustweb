use tonic::{Request, Response, Status, transport::Server};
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
}
