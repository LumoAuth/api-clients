# \AdminAgentStopsApi

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**admin_agent_stops_kill_switch_test_last**](AdminAgentStopsApi.md#admin_agent_stops_kill_switch_test_last) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops/kill-switch-test | Get the result of the last kill switch test
[**admin_agent_stops_kill_switch_test_run**](AdminAgentStopsApi.md#admin_agent_stops_kill_switch_test_run) | **POST** /orgs/{orgId}/api/v1/admin/agent-stops/kill-switch-test | Test the kill switch on a disposable agent
[**admin_agent_stops_list**](AdminAgentStopsApi.md#admin_agent_stops_list) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops | List the stops of agents
[**admin_agent_stops_report**](AdminAgentStopsApi.md#admin_agent_stops_report) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops/{stopId} | Get the containment report of one stop
[**admin_agent_stops_rules**](AdminAgentStopsApi.md#admin_agent_stops_rules) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops/rules | List the automatic stop rules
[**admin_agent_stops_rules_update**](AdminAgentStopsApi.md#admin_agent_stops_rules_update) | **PUT** /orgs/{orgId}/api/v1/admin/agent-stops/rules | Change automatic stop rules



## admin_agent_stops_kill_switch_test_last

> models::AdminAgentStopsKillSwitchTestLastResponse admin_agent_stops_kill_switch_test_last(org_id)
Get the result of the last kill switch test

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |

### Return type

[**models::AdminAgentStopsKillSwitchTestLastResponse**](AdminAgentStopsKillSwitchTestLastResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agent_stops_kill_switch_test_run

> models::AdminAgentStopsKillSwitchTestRunResponse admin_agent_stops_kill_switch_test_run(org_id)
Test the kill switch on a disposable agent

Creates a test agent, issues it a token, suspends it, checks that the token and the agent are refused, and deletes it. No real agent is touched. At most one test per organization per minute.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |

### Return type

[**models::AdminAgentStopsKillSwitchTestRunResponse**](AdminAgentStopsKillSwitchTestRunResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agent_stops_list

> models::AdminAgentStopsListResponse admin_agent_stops_list(org_id, agent_id, limit)
List the stops of agents

Newest first: every use of the kill switch, every automatic stop and every deletion. Kill switch tests are left out unless an agent id of a test agent is given.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**agent_id** | Option<**String**> | Only the stops of this agent. |  |
**limit** | Option<**i32**> |  |  |[default to 20]

### Return type

[**models::AdminAgentStopsListResponse**](AdminAgentStopsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agent_stops_report

> models::AdminAgentStopsReportResponse admin_agent_stops_report(org_id, stop_id)
Get the containment report of one stop

What the stop ended, where it holds already, until when a token that was alive can still be accepted by a resource server that verifies it by itself, what LumoAuth admitted for the agent after the stop (this list should be empty) and what was reported after the stop.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**stop_id** | **String** |  | [required] |

### Return type

[**models::AdminAgentStopsReportResponse**](AdminAgentStopsReportResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agent_stops_rules

> models::AdminAgentStopsRulesResponse admin_agent_stops_rules(org_id)
List the automatic stop rules

Every rule with its threshold, its response (alert or suspend), the fixed window, the default and the range that the threshold may take.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |

### Return type

[**models::AdminAgentStopsRulesResponse**](AdminAgentStopsRulesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agent_stops_rules_update

> models::AdminAgentStopsRulesResponse admin_agent_stops_rules_update(org_id, admin_agent_stops_rules_update_request)
Change automatic stop rules

Send only the rules to change. A rule that is not named keeps its setting. A threshold outside the rule's range is refused, and so is an unknown rule or field value. The change is written to the audit log.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**admin_agent_stops_rules_update_request** | [**AdminAgentStopsRulesUpdateRequest**](AdminAgentStopsRulesUpdateRequest.md) |  | [required] |

### Return type

[**models::AdminAgentStopsRulesResponse**](AdminAgentStopsRulesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

