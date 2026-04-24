use std::fmt::Debug;
use std::marker::Send;

pub trait LoFeatures: Debug + Send + Sync{
    fn new(data: &[u8]) -> Self where Self: Sized;
    fn print(&self) -> Vec<f32>;
    fn add(&mut self, data: &[u8]);
    fn count(&self) -> usize;
    fn len(&self) -> usize;
}

