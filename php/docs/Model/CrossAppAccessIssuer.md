# # CrossAppAccessIssuer

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **int** |  |
**issuer** | **string** |  |
**jwksUri** | **string** | null &#x3D; found through the issuer&#39;s metadata. |
**allowedClientId** | **string** | Only assertions that name this client_id are accepted. |
**allowedRedeemingClientIds** | **string[]** | The clients that may redeem; [] &#x3D; every client with redemption on. |
**subjectMappingStrategy** | **string** | How the person of an assertion is found: email &#x3D; by verified email address. | [readonly]
**enabled** | **bool** |  |
**createdAt** | **\DateTime** |  |

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
