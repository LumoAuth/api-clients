# CrossAppAccessIssuerWrite

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**issuer** | Option<**String**> | https issuer URL, as in the iss claim. Unique in the organization. | [optional]
**jwks_uri** | Option<**String**> | https address of the provider's public keys, publicly reachable. | [optional]
**allowed_client_id** | Option<**String**> | client_id of a confidential client of the organization. | [optional]
**allowed_redeeming_client_ids** | Option<**Vec<String>**> |  | [optional]
**enabled** | Option<**bool**> |  | [optional][default to true]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


