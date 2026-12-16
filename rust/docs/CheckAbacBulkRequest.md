# CheckAbacBulkRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**checks** | [**Vec<std::collections::HashMap<String, serde_json::Value>>**](std::collections::HashMap.md) | Each {\"resourceType\", \"action\", \"resourceId\"}. | 
**user_id** | Option<[**uuid::Uuid**](uuid::Uuid.md)> | Ask about this user instead of the caller, for every check. Needs the `authz:check` scope (or the `authz.check` permission). Required with an API key. | [optional]
**environment** | Option<[**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


