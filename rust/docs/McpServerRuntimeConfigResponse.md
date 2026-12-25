# McpServerRuntimeConfigResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**server_id** | Option<**String**> |  | [optional]
**status** | Option<**String**> |  | [optional]
**resource** | Option<**String**> |  | [optional]
**require_dpop** | Option<**bool**> |  | [optional]
**scopes_supported** | Option<**Vec<String>**> |  | [optional]
**token_lifetime** | Option<**i32**> |  | [optional]
**checks** | Option<[**models::McpServerRuntimeConfigResponseChecks**](McpServerRuntimeConfigResponseChecks.md)> |  | [optional]
**tool_policy** | Option<[**models::McpServerRuntimeConfigResponseToolPolicy**](McpServerRuntimeConfigResponseToolPolicy.md)> |  | [optional]
**tool_pinning** | Option<[**models::McpServerRuntimeConfigResponseToolPinning**](McpServerRuntimeConfigResponseToolPinning.md)> |  | [optional]
**tools** | Option<[**Vec<serde_json::Value>**](serde_json::Value.md)> |  | [optional]
**review_url** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


