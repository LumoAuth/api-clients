# CrossAppAccessPolicyWrite

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**client_id** | Option<**String**> | client_id of one of the organization's clients. | [optional]
**target_audience** | Option<**String**> | https issuer URL. One policy per client and target. | [optional]
**target_client_id** | Option<**String**> | Required for an active policy, except for a client that is identified by a client ID metadata document. | [optional]
**allowed_scopes** | Option<**Vec<String>**> |  | [optional]
**active** | Option<**bool**> |  | [optional][default to true]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


