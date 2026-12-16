# # CrossAppAccessIssuerWrite

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**issuer** | **string** | https issuer URL, as in the iss claim. Unique in the organization. | [optional]
**jwksUri** | **string** | https address of the provider&#39;s public keys, publicly reachable. | [optional]
**allowedClientId** | **string** | client_id of a confidential client of the organization. | [optional]
**allowedRedeemingClientIds** | **string[]** |  | [optional]
**enabled** | **bool** |  | [optional] [default to true]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
