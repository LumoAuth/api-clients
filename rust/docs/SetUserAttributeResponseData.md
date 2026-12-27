# SetUserAttributeResponseData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**user_id** | Option<[**uuid::Uuid**](uuid::Uuid.md)> |  | [optional]
**attribute_slug** | Option<**String**> |  | [optional]
**value** | Option<[**serde_json::Value**](.md)> | The stored value (any JSON type) | [optional]
**defined** | Option<**bool**> | Whether a user attribute with this slug is defined. When false, the value is stored as a trait that policies read only as `user.trait_<slug>`. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


