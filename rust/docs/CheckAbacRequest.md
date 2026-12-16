# CheckAbacRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**resource_type** | **String** |  | 
**action** | **String** |  | 
**resource_id** | Option<**String**> |  | [optional]
**user_id** | Option<[**uuid::Uuid**](uuid::Uuid.md)> | Ask about this user instead of the caller. Needs the `authz:check` scope (or the `authz.check` permission). Required with an API key. | [optional]
**environment** | Option<[**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md)> | Values of defined environment attributes. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


