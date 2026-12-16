# LumoAuth.ApiClient.Model.CrossAppAccessPolicyWrite
Fields of POST /admin/cross-app-access/policies (clientId and targetAudience are required there) and PATCH /admin/cross-app-access/policies/{policyId} (only the fields that are sent change). An unknown field is refused.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ClientId** | **string** | client_id of one of the organization&#39;s clients. | [optional] 
**TargetAudience** | **string** | https issuer URL. One policy per client and target. | [optional] 
**TargetClientId** | **string** | Required for an active policy, except for a client that is identified by a client ID metadata document. | [optional] 
**AllowedScopes** | **List&lt;string&gt;** |  | [optional] 
**Active** | **bool** |  | [optional] [default to true]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

