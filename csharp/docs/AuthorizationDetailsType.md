# LumoAuth.ApiClient.Model.AuthorizationDetailsType
An RFC 9396 authorization details type that the organization's applications may request in a user sign-in.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Id** | **int** |  | 
**Type** | **string** | The identifier that a request names in authorization_details[].type. Cannot change. | 
**Name** | **string** | Shown on the consent page. | 
**Description** | **string** | Shown on the consent page under the name. | 
**AllowedFields** | **List&lt;AuthorizationDetailsType.AllowedFieldsEnum&gt;** | The common fields that a request of this type may carry; null &#x3D; all of them. | 
**AllowedActions** | **List&lt;string&gt;** | The values that actions may hold; null &#x3D; any value. | 
**CreatedAt** | **DateTime** |  | 
**UpdatedAt** | **DateTime** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

