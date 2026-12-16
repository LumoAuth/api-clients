

# CrossAppAccessPolicy

Lets one client obtain identity assertions for one authorization server.

## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**id** | **Integer** |  |  |
|**clientId** | **String** | client_id of the requesting client in this organization. |  |
|**targetAudience** | **String** | Issuer URL of the target authorization server. |  |
|**targetClientId** | **String** | The client ID that this client has at the target; the client_id of the assertions. |  |
|**allowedScopes** | **List&lt;String&gt;** | The most that an assertion may carry; [] &#x3D; no scopes. |  |
|**active** | **Boolean** |  |  |
|**createdAt** | **OffsetDateTime** |  |  |



