# # CrossAppAccessPolicy

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **int** |  |
**clientId** | **string** | client_id of the requesting client in this organization. |
**targetAudience** | **string** | Issuer URL of the target authorization server. |
**targetClientId** | **string** | The client ID that this client has at the target; the client_id of the assertions. |
**allowedScopes** | **string[]** | The most that an assertion may carry; [] &#x3D; no scopes. |
**active** | **bool** |  |
**createdAt** | **\DateTime** |  |

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
