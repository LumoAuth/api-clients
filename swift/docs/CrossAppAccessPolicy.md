# CrossAppAccessPolicy

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **Int** |  | 
**clientId** | **String** | client_id of the requesting client in this organization. | 
**targetAudience** | **String** | Issuer URL of the target authorization server. | 
**targetClientId** | **String** | The client ID that this client has at the target; the client_id of the assertions. | 
**allowedScopes** | **[String]** | The most that an assertion may carry; [] &#x3D; no scopes. | 
**active** | **Bool** |  | 
**createdAt** | **Date** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


