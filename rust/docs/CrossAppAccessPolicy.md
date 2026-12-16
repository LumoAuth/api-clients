# CrossAppAccessPolicy

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **i32** |  | 
**client_id** | **String** | client_id of the requesting client in this organization. | 
**target_audience** | **String** | Issuer URL of the target authorization server. | 
**target_client_id** | Option<**String**> | The client ID that this client has at the target; the client_id of the assertions. | 
**allowed_scopes** | **Vec<String>** | The most that an assertion may carry; [] = no scopes. | 
**active** | **bool** |  | 
**created_at** | **String** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


