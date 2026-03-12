pub fn ok(body:&str)->String{
    format!("HTTP/1.1 200 OK\r\nContent length = {}\r\n\r\n{}",
            body.len(),body)
}

pub fn not_found()->String{
    let body = "404 ERROR NOT FOUND";
    format!("HTTP/1.1 404 NOT FOUND\r\nContent length = {}\r\n\r\n{}",
            body.len(),body)
}