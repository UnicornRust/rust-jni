use std::{net::SocketAddr, u16};

use jni::{
    objects::{JClass, JObject, JString, JValue},
    sys::jint,
    JNIEnv,
};
use tokio::runtime::Runtime;
use warp::Filter;

#[macro_use]
extern crate jni;

#[no_mangle]
pub extern "C" fn Java_com_edu_websocket_calls_RustHttpServer_startServer(
    _env: JNIEnv,
    _class: JClass,
    port: jint,
) {
    let runtime = Runtime::new().unwrap();

    runtime.block_on(async move {
        let hello = warp::path::end().map(|| "hello world");

        let addr = SocketAddr::from(([127, 0, 0, 1], port as u16));
        warp::serve(hello).run(addr).await;
    })
}

#[no_mangle]
pub extern "C" fn Java_com_edu_websocket_calls_RustServer_parseData<'local>(
     env: &mut JNIEnv<'local>,
    _class: JClass<'local>,
    data: JString<'local>,
) -> JObject<'local> {
    let value = env.get_string(&data).expect("Canot get input String");
    let jc_rec = env
        .find_class("")
        .unwrap();

    let jf_epc = env
        .get_field_id(&jc_rec, "epc", "Ljava/lang/String;")
        .unwrap();
    let jf_tid = env
        .get_field_id(&jc_rec, "tid", "Ljava/lang/String;")
        .unwrap();

    let mut jo_rec = env.alloc_object(&jc_rec).unwrap();

    let epc_str = env.new_string(value.to_string_lossy()).expect("epc is not valid");

    let jo_rec = env.new_object( 
        "com/edu/websocket/entity/ScanResult", 
        "(Ljava/lang/String;)V",
        &[JValue::Object(env.new_string("").unwrap().into())],
    ).expect("failure");
    // env.set_field(
    //     jo_rec, 
    //     "epc", 
    //     jf_tid,
    //     &[JValue::from(JObject::from(epc_str))]
    // ).expect("failure");

    jo_rec
}
