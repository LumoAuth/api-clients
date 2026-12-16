# LumoAuth.ApiClient.Model.CrossAppAccessIssuerWrite
Fields of POST /admin/cross-app-access/trusted-issuers (issuer is required there) and PATCH /admin/cross-app-access/trusted-issuers/{issuerId} (only the fields that are sent change). An unknown field is refused.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Issuer** | **string** | https issuer URL, as in the iss claim. Unique in the organization. | [optional] 
**JwksUri** | **string** | https address of the provider&#39;s public keys, publicly reachable. | [optional] 
**AllowedClientId** | **string** | client_id of a confidential client of the organization. | [optional] 
**AllowedRedeemingClientIds** | **List&lt;string&gt;** |  | [optional] 
**Enabled** | **bool** |  | [optional] [default to true]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

