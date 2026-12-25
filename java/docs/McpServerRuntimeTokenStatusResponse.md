

# McpServerRuntimeTokenStatusResponse


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**active** | **Boolean** |  |  [optional] |
|**exp** | **Integer** | Expiry of the token (Unix time), when active. |  [optional] |
|**reason** | [**ReasonEnum**](#ReasonEnum) | Why the token is not active. |  [optional] |



## Enum: ReasonEnum

| Name | Value |
|---- | -----|
| INVALID | &quot;invalid&quot; |
| REVOKED | &quot;revoked&quot; |
| SUBJECT_INACTIVE | &quot;subject_inactive&quot; |
| CLIENT_INACTIVE | &quot;client_inactive&quot; |
| SERVER_INACTIVE | &quot;server_inactive&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



