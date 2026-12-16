# CrossAppAccessIssuer

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **i32** |  | 
**issuer** | **String** |  | 
**jwks_uri** | Option<**String**> | null = found through the issuer's metadata. | 
**allowed_client_id** | Option<**String**> | Only assertions that name this client_id are accepted. | 
**allowed_redeeming_client_ids** | **Vec<String>** | The clients that may redeem; [] = every client with redemption on. | 
**subject_mapping_strategy** | **String** | How the person of an assertion is found: email = by verified email address. | [readonly]
**enabled** | **bool** |  | 
**created_at** | **String** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


