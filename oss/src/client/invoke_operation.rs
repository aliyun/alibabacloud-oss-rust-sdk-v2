use crate::client::ClientOptions;
use crate::{OperationInput, OperationOutput};

impl super::Client {
    /// Performs a raw operation on the client.
    ///
    /// This method allows you to perform a raw operation on the client by
    /// providing an `OperationInput` and a list of optional functions that
    /// can modify the `ClientOptions`.
    ///
    /// # Arguments
    ///
    /// * `input` - The `OperationInput` containing the necessary parameters for
    ///   the operation.
    /// * `opt_fns` - A list of optional functions that can modify the
    ///   `ClientOptions`.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `OperationOutput` if the operation is
    /// successful, or a boxed `dyn std::error::Error` if an error occurs
    /// during the operation.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::RequestCommon;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationInput;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let input = OperationInput::default();
    ///
    /// let result = client.invoke_operation(input, vec![]).await;
    /// match result {
    ///     Ok(output) => {
    ///         // Handle successful operation output
    ///     }
    ///     Err(err) => {
    ///         // Handle error
    ///     }
    /// }
    /// # })
    /// ```
    #[allow(clippy::type_complexity)]
    pub async fn invoke_operation(
        &self,
        input: OperationInput,
        opt_fns: Vec<fn(&mut ClientOptions)>,
    ) -> Result<OperationOutput, Box<dyn std::error::Error + Send + Sync>> {
        if let Some(err) = input.validate().err() {
            return Err(err);
        }
        // let mut input = input.clone();
        // extend_headers_case_insensitive(&mut input.headers, &request_common.headers);
        // extend_headers_case_insensitive(&mut input.parameters,
        // &request_common.parameters);

        let output = self.invoke_operation_inner(input, opt_fns).await?;

        Ok(output)
    }
}
