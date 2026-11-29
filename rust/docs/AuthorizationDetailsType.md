# AuthorizationDetailsType

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **i32** |  | 
**r#type** | **String** | The identifier that a request names in authorization_details[].type. Cannot change. | 
**name** | **String** | Shown on the consent page. | 
**description** | Option<**String**> | Shown on the consent page under the name. | 
**allowed_fields** | Option<**Vec<String>**> | The common fields that a request of this type may carry; null = all of them. | 
**allowed_actions** | Option<**Vec<String>**> | The values that actions may hold; null = any value. | 
**created_at** | **String** |  | 
**updated_at** | **String** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


