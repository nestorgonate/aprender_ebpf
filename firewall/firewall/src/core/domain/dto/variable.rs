pub struct Response<T>{
    pub data: T,
    pub status: bool,
    pub http_code: u16,
    pub msg: String,
}

impl<T: Default> Default for Response<T>{
    fn default() -> Self{
        Self{
            data: T::default(),
            status: false,
            http_code: 0,
            msg: String::new(),
        }
    }
}