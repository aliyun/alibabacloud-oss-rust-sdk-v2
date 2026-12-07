use crate::{OperationInput, OperationOptions, OperationOutput};

impl super::Client {
    /// Performs a raw operation on the client.
    ///
    /// This is the generic call entry point. It forwards to the shared engine
    /// (`ClientImpl`), which validates the input, builds the request and runs
    /// it through the executor stack. Per-request overrides are carried by
    /// [`OperationOptions`].
    ///
    /// The input is borrowed and left intact; the engine receives a clone.
    ///
    /// # Arguments
    ///
    /// * `input` - The `OperationInput` containing the necessary parameters for
    ///   the operation.
    /// * `opts` - Per-operation options overriding the client-level defaults.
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
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::{OperationInput, OperationOptions};
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let input = OperationInput::default();
    ///
    /// let result = client.invoke_operation(&input, OperationOptions::default()).await;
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
    pub async fn invoke_operation(
        &self,
        input: &OperationInput,
        opts: OperationOptions,
    ) -> Result<OperationOutput, Box<dyn std::error::Error + Send + Sync>> {
        self.inner.invoke_operation(input.clone(), opts).await
    }
}
