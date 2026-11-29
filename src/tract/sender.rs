
use crate::error::TractError;
use super::{ Tract, receiver::ReceiverInfo };


/// Represents a tract endpoint capable of sending impulses.
///
/// WARNING: Contains async methods. 
/// Use of `async fn` in public traits is discouraged as auto trait bounds cannot be specified.
///
/// Intended for development of `brainstorm-lib` and `phantom_limb`, not for public implementation.
/// Use at your own discretion.
#[allow(async_fn_in_trait)]
pub trait TractSender: Tract {

    /// Link the sender to receiver if they are compatible.
    /// This method only sets the sender's address based on the receiver;
    /// use the async method `connect` to connect the socket.
    fn link(&mut self, report: ReceiverInfo) -> Result<(), TractError> {

        if *self.id() == report.id {

            let num_senders = self.num_fibers();
            let num_fibers = report.num_fibers;

            if num_senders == num_fibers {

                *self.address_mut() = report.address;
                Ok(())

            } else {

                Err(TractError::FiberCountMismatch(
                    num_senders,
                    num_fibers
                ))
            }

        } else {

            let error = brainstorm_id::error::BadTractID::Mismatch {
                expected: self.id().clone(),
                found: report.id.clone(),
            };

            Err(error.into())
        }
    }

    /// Connect the sender's UdpSocket to the stored address.
    /// Must be called from within the `tokio` runtime, 
    /// but before starting the neurotransmission loop.
    async fn connect(&self) -> Result<(), std::io::Error> {
        self.socket().connect(self.address()).await
    }

}

