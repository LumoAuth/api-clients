

# AdminAgentStopsReportResponseData


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**stop** | **Object** |  |  [optional] |
|**ended** | **Object** | total, tokens, jit, vault, approvals, and detail with every counter of the kill switch. |  [optional] |
|**enforcementPoints** | [**List&lt;AdminAgentStopsReportResponseDataEnforcementPointsItem&gt;**](AdminAgentStopsReportResponseDataEnforcementPointsItem.md) |  |  [optional] |
|**worstCase** | [**AdminAgentStopsReportResponseDataWorstCase**](AdminAgentStopsReportResponseDataWorstCase.md) |  |  [optional] |
|**admittedAfterStop** | **List&lt;Object&gt;** |  |  [optional] |
|**reportedAfterStop** | **List&lt;Object&gt;** |  |  [optional] |
|**refusedAfterStop** | [**List&lt;AdminAgentStopsReportResponseDataRefusedAfterStopItem&gt;**](AdminAgentStopsReportResponseDataRefusedAfterStopItem.md) | Refusals at an enforcement point after the stop, from the audit entries &#x60;mcp.token.refused&#x60; and &#x60;mcp.request.refused&#x60;. An entry with &#x60;names_agent: false&#x60; is a count that an MCP server reported without naming the caller. |  [optional] |
|**recordsWaiting** | **Integer** | Action records of the organization that are stored and do not have their position in the chain yet. They are not in the two record lists until they have it. |  [optional] |
|**generatedAt** | **OffsetDateTime** |  |  [optional] |



