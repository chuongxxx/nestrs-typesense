//! Typesense SDK integration. All upstream codegen and ergonomic APIs remain available.
use nest_core::{
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{
        AsyncModuleOptions, ModuleDefinition, ModuleMetadata, NativeProvider,
    },
};
use std::sync::Arc;
pub use typesense as sdk;
pub use typesense::*;

#[derive(Default)]
pub struct TypesenseModule;

impl TypesenseModule {
    /// Register the caller-configured Typesense client as a Nest provider.
    pub fn register(client: Client) -> ModuleDefinition {
        let token = InjectionToken::of::<Client>();
        let mut module = ModuleMetadata::new::<Self>("TypesenseModule");
        module.providers.push(NativeProvider::value(
            token.clone(),
            "TypesenseClient",
            Arc::new(client),
        ));
        module.exports.push(token);
        ModuleDefinition::dynamic_module(module)
    }

    /// Resolve settings via Nest before constructing the upstream SDK client.
    pub fn register_async(options: AsyncModuleOptions<Client>) -> ModuleDefinition {
        let token = InjectionToken::of::<Client>();
        let mut module = ModuleMetadata::new::<Self>("TypesenseModule");
        module.exports.push(token.clone());
        module.registerAsync(token, options)
    }
}
