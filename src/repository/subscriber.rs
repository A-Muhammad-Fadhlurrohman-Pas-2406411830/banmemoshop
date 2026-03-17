use dashmap::DashMap;
use lazy_statis::lazy_statis;
use crate::model::subscriber::Subscriber;

//Singleton of Database
lazy_static! {
    static ref SUBSCRIBERS: DashMap<String, DashMap<String, Subscriber>> = Dashmap::new();
}

pub struct SubscriberRepository;

impl SubscriberRepository {
}