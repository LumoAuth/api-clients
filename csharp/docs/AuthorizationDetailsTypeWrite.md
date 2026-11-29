# LumoAuth.ApiClient.Model.AuthorizationDetailsTypeWrite
Fields of POST /admin/authorization-details-types (type and name are required there) and PATCH /admin/authorization-details-types/{typeId} (only the fields that are sent change; type cannot change).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Type** | **string** | 1 to 128 characters of a name or URI: letters, digits and URI characters, starting with a letter or digit, no spaces. Unique in the organization. | [optional] 
**Name** | **string** |  | [optional] 
**Description** | **string** |  | [optional] 
**AllowedFields** | **List&lt;AuthorizationDetailsTypeWrite.AllowedFieldsEnum&gt;** | null (the default) &#x3D; every common field. | [optional] 
**AllowedActions** | **List&lt;string&gt;** | null (the default) &#x3D; any action. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

