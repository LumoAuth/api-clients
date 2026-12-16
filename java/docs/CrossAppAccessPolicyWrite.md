

# CrossAppAccessPolicyWrite

Fields of POST /admin/cross-app-access/policies (clientId and targetAudience are required there) and PATCH /admin/cross-app-access/policies/{policyId} (only the fields that are sent change). An unknown field is refused.

## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**clientId** | **String** | client_id of one of the organization&#39;s clients. |  [optional] |
|**targetAudience** | **String** | https issuer URL. One policy per client and target. |  [optional] |
|**targetClientId** | **String** | Required for an active policy, except for a client that is identified by a client ID metadata document. |  [optional] |
|**allowedScopes** | **List&lt;String&gt;** |  |  [optional] |
|**active** | **Boolean** |  |  [optional] |



