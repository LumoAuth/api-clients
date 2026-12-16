# LumoAuth.ApiClient.Model.CrossAppAccessPolicy
Lets one client obtain identity assertions for one authorization server.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Id** | **int** |  | 
**ClientId** | **string** | client_id of the requesting client in this organization. | 
**TargetAudience** | **string** | Issuer URL of the target authorization server. | 
**TargetClientId** | **string** | The client ID that this client has at the target; the client_id of the assertions. | 
**AllowedScopes** | **List&lt;string&gt;** | The most that an assertion may carry; [] &#x3D; no scopes. | 
**Active** | **bool** |  | 
**CreatedAt** | **DateTime** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

