use hello_world::greeter_client::GreeterClient;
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
}