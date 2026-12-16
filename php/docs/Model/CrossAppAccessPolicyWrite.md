# # CrossAppAccessPolicyWrite

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**clientId** | **string** | client_id of one of the organization&#39;s clients. | [optional]
**targetAudience** | **string** | https issuer URL. One policy per client and target. | [optional]
**targetClientId** | **string** | Required for an active policy, except for a client that is identified by a client ID metadata document. | [optional]
**allowedScopes** | **string[]** |  | [optional]
**active** | **bool** |  | [optional] [default to true]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
