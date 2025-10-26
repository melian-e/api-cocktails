/*
   Module `ports` specifies the API by which external modules interact with the blog domain.

   All traits are bounded by `Send + Sync + 'static`, since their implementations must be shareable
   between request-handling threads.

   Trait methods are explicitly asynchronous, including `Send` bounds on response types,
   since the application is expected to always run in a multithreaded environment.
*/

use std::future::Future;

use crate::app::domain::{
    common::models::id::Id,
    users::models::create_user::{ CreateUserError, CreateUserRequest, HashedCreateUserRequest },
};

pub trait UserService: Clone + Send + Sync + 'static {
    fn create_user(
        &self,
        req: &CreateUserRequest
    ) -> impl Future<Output = Result<Id, CreateUserError>> + Send;
}

pub trait UserRepository: Send + Sync + Clone + 'static {
    fn create_user(
        &self,
        req: &HashedCreateUserRequest
    ) -> impl Future<Output = Result<Id, CreateUserError>> + Send;
}
