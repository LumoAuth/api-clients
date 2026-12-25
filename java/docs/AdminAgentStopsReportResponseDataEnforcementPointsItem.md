

# AdminAgentStopsReportResponseDataEnforcementPointsItem


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**type** | [**TypeEnum**](#TypeEnum) |  |  [optional] |
|**name** | **String** |  |  [optional] |
|**state** | [**StateEnum**](#StateEnum) | enforced: LumoAuth itself. confirmed: the point asked LumoAuth after the stop. until_token_expiry: it held a live token and has not asked since. not_asked_since: no live token and no question since the stop. |  [optional] |
|**lastCheckedAt** | **OffsetDateTime** |  |  [optional] |
|**tokenExpiresAt** | **OffsetDateTime** |  |  [optional] |



## Enum: TypeEnum

| Name | Value |
|---- | -----|
| LUMOAUTH | &quot;lumoauth&quot; |
| MCP_SERVER | &quot;mcp_server&quot; |
| RESOURCE | &quot;resource&quot; |
| CLIENT | &quot;client&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: StateEnum

| Name | Value |
|---- | -----|
| ENFORCED | &quot;enforced&quot; |
| CONFIRMED | &quot;confirmed&quot; |
| UNTIL_TOKEN_EXPIRY | &quot;until_token_expiry&quot; |
| NOT_ASKED_SINCE | &quot;not_asked_since&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



