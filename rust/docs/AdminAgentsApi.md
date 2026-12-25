# \AdminAgentsApi

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**admin_agent_limits_create**](AdminAgentsApi.md#admin_agent_limits_create) | **POST** /orgs/{orgId}/api/v1/admin/agent-limits | Create a limit rule
[**admin_agent_limits_delete**](AdminAgentsApi.md#admin_agent_limits_delete) | **DELETE** /orgs/{orgId}/api/v1/admin/agent-limits/{limitId} | Delete a limit rule
[**admin_agent_limits_get**](AdminAgentsApi.md#admin_agent_limits_get) | **GET** /orgs/{orgId}/api/v1/admin/agent-limits/{limitId} | Get a limit rule
[**admin_agent_limits_list**](AdminAgentsApi.md#admin_agent_limits_list) | **GET** /orgs/{orgId}/api/v1/admin/agent-limits | List limit rules
[**admin_agent_limits_update**](AdminAgentsApi.md#admin_agent_limits_update) | **PATCH** /orgs/{orgId}/api/v1/admin/agent-limits/{limitId} | Change a limit rule
[**admin_agents_activate**](AdminAgentsApi.md#admin_agents_activate) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/activate | Activate an agent
[**admin_agents_agents_disable**](AdminAgentsApi.md#admin_agents_agents_disable) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/disable | Disable agent
[**admin_agents_agents_enable**](AdminAgentsApi.md#admin_agents_agents_enable) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/enable | Enable agent
[**admin_agents_agents_rotate_key**](AdminAgentsApi.md#admin_agents_agents_rotate_key) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/rotate-key | Rotate agent API key
[**admin_agents_create**](AdminAgentsApi.md#admin_agents_create) | **POST** /orgs/{orgId}/api/v1/admin/agents | Create a new agent
[**admin_agents_deactivate**](AdminAgentsApi.md#admin_agents_deactivate) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/deactivate | Deactivate an agent
[**admin_agents_delete**](AdminAgentsApi.md#admin_agents_delete) | **DELETE** /orgs/{orgId}/api/v1/admin/agents/{agentId} | Delete an agent
[**admin_agents_generate_token**](AdminAgentsApi.md#admin_agents_generate_token) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/token | Generate a token for the agent
[**admin_agents_get**](AdminAgentsApi.md#admin_agents_get) | **GET** /orgs/{orgId}/api/v1/admin/agents/{agentId} | Get a single agent by ID or agentId
[**admin_agents_get_scopes**](AdminAgentsApi.md#admin_agents_get_scopes) | **GET** /orgs/{orgId}/api/v1/admin/agents/{agentId}/scopes | Get agent scopes/capabilities
[**admin_agents_list**](AdminAgentsApi.md#admin_agents_list) | **GET** /orgs/{orgId}/api/v1/admin/agents | List all agents in the tenant
[**admin_agents_report_usage**](AdminAgentsApi.md#admin_agents_report_usage) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/usage | Report model tokens and cost for an agent
[**admin_agents_revoke_key**](AdminAgentsApi.md#admin_agents_revoke_key) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/revoke-key | Revoke agent API key (nullify it so it can no longer authenticate)
[**admin_agents_rotate_credentials**](AdminAgentsApi.md#admin_agents_rotate_credentials) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/rotate-credentials | Rotate agent credentials
[**admin_agents_set_scopes**](AdminAgentsApi.md#admin_agents_set_scopes) | **PUT** /orgs/{orgId}/api/v1/admin/agents/{agentId}/scopes | Update agent scopes/capabilities
[**patch_admin_agents_update**](AdminAgentsApi.md#patch_admin_agents_update) | **PATCH** /orgs/{orgId}/api/v1/admin/agents/{agentId} | Update an existing agent
[**put_admin_agents_update**](AdminAgentsApi.md#put_admin_agents_update) | **PUT** /orgs/{orgId}/api/v1/admin/agents/{agentId} | Update an existing agent



## admin_agent_limits_create

> models::AdminAgentLimitsCreateResponse admin_agent_limits_create(org_id, admin_agent_limits_create_request)
Create a limit rule

Creates a rule that limits how often an agent may do an action, how much the amounts may sum up to, or both. The rule applies from the next decision on. Your plan sets how many rules an organization may have.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**admin_agent_limits_create_request** | [**AdminAgentLimitsCreateRequest**](AdminAgentLimitsCreateRequest.md) |  | [required] |

### Return type

[**models::AdminAgentLimitsCreateResponse**](AdminAgentLimitsCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agent_limits_delete

> models::MessageResponse admin_agent_limits_delete(org_id, limit_id)
Delete a limit rule

Deletes the rule and its counters. The action is no longer limited by it from the next decision on.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**limit_id** | **String** |  | [required] |

### Return type

[**models::MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agent_limits_get

> models::AdminAgentLimitsCreateResponse admin_agent_limits_get(org_id, limit_id)
Get a limit rule

One rule, with what it has counted in the window that is running now.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**limit_id** | **String** |  | [required] |

### Return type

[**models::AdminAgentLimitsCreateResponse**](AdminAgentLimitsCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agent_limits_list

> models::AdminAgentLimitsListResponse admin_agent_limits_list(org_id, agent_id)
List limit rules

Every limit rule of the organization, oldest first, each with what it has counted in the window that is running now. With agent_id, only the rules written for that agent (rules for every agent are not included).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**agent_id** | Option<**String**> | Only the rules written for this agent. |  |

### Return type

[**models::AdminAgentLimitsListResponse**](AdminAgentLimitsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agent_limits_update

> models::AdminAgentLimitsCreateResponse admin_agent_limits_update(org_id, limit_id, admin_agent_limits_update_request)
Change a limit rule

Changes the fields that you send; the others keep their value. A change of action, scope, window, currency or agent starts the count of the rule again, because the earlier count was for another rule. Send \"max_amount\": null or \"max_count\": null to remove one ceiling; a rule keeps at least one.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**limit_id** | **String** |  | [required] |
**admin_agent_limits_update_request** | [**AdminAgentLimitsUpdateRequest**](AdminAgentLimitsUpdateRequest.md) |  | [required] |

### Return type

[**models::AdminAgentLimitsCreateResponse**](AdminAgentLimitsCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agents_activate

> models::AdminAgentsActivateResponse admin_agents_activate(org_id, agent_id)
Activate an agent

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**agent_id** | **String** |  | [required] |

### Return type

[**models::AdminAgentsActivateResponse**](AdminAgentsActivateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agents_agents_disable

> models::AdminAgentsAgentsDisableResponse admin_agents_agents_disable(org_id, agent_id)
Disable agent

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**agent_id** | **String** |  | [required] |

### Return type

[**models::AdminAgentsAgentsDisableResponse**](AdminAgentsAgentsDisableResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agents_agents_enable

> models::AdminAgentsAgentsEnableResponse admin_agents_agents_enable(org_id, agent_id)
Enable agent

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**agent_id** | **String** |  | [required] |

### Return type

[**models::AdminAgentsAgentsEnableResponse**](AdminAgentsAgentsEnableResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agents_agents_rotate_key

> models::AdminAgentsAgentsRotateKeyResponse admin_agents_agents_rotate_key(org_id, agent_id, admin_agents_agents_rotate_key_request)
Rotate agent API key

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**agent_id** | **String** |  | [required] |
**admin_agents_agents_rotate_key_request** | Option<[**AdminAgentsAgentsRotateKeyRequest**](AdminAgentsAgentsRotateKeyRequest.md)> | Optional lifetime of the new API key. Without either field the current expiry date is kept, unless it has already passed (then the new key gets 180 days). |  |

### Return type

[**models::AdminAgentsAgentsRotateKeyResponse**](AdminAgentsAgentsRotateKeyResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agents_create

> models::AdminAgentsCreateResponse admin_agents_create(org_id, admin_agents_create_request)
Create a new agent

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**admin_agents_create_request** | [**AdminAgentsCreateRequest**](AdminAgentsCreateRequest.md) |  | [required] |

### Return type

[**models::AdminAgentsCreateResponse**](AdminAgentsCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agents_deactivate

> models::AdminAgentsDeactivateResponse admin_agents_deactivate(org_id, agent_id)
Deactivate an agent

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**agent_id** | **String** |  | [required] |

### Return type

[**models::AdminAgentsDeactivateResponse**](AdminAgentsDeactivateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agents_delete

> models::AdminAgentsDeleteResponse admin_agents_delete(org_id, agent_id)
Delete an agent

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**agent_id** | **String** |  | [required] |

### Return type

[**models::AdminAgentsDeleteResponse**](AdminAgentsDeleteResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agents_generate_token

> models::AdminAgentsGenerateTokenResponse admin_agents_generate_token(org_id, agent_id, admin_agents_generate_token_request)
Generate a token for the agent

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**agent_id** | **String** |  | [required] |
**admin_agents_generate_token_request** | Option<[**AdminAgentsGenerateTokenRequest**](AdminAgentsGenerateTokenRequest.md)> |  |  |

### Return type

[**models::AdminAgentsGenerateTokenResponse**](AdminAgentsGenerateTokenResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agents_get

> models::AdminAgentsGetResponse admin_agents_get(org_id, agent_id)
Get a single agent by ID or agentId

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**agent_id** | **String** |  | [required] |

### Return type

[**models::AdminAgentsGetResponse**](AdminAgentsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agents_get_scopes

> models::AdminAgentsGetScopesResponse admin_agents_get_scopes(org_id, agent_id)
Get agent scopes/capabilities

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**agent_id** | **String** |  | [required] |

### Return type

[**models::AdminAgentsGetScopesResponse**](AdminAgentsGetScopesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agents_list

> models::AdminAgentsListResponse admin_agents_list(org_id, sort_by, sort_dir)
List all agents in the tenant

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**sort_by** | Option<**String**> | Sort field. Default: name. Another value is ignored. |  |
**sort_dir** | Option<**String**> | Sort direction, used with sortBy. |  |[default to ASC]

### Return type

[**models::AdminAgentsListResponse**](AdminAgentsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agents_report_usage

> models::AdminAgentsReportUsageResponse admin_agents_report_usage(org_id, agent_id, admin_agents_report_usage_request)
Report model tokens and cost for an agent

For a trusted component of your organization, such as an AI gateway's spend callback or an orchestrator, that sees the agent's model calls. Adds the tokens and cost to the agent's budget windows (current UTC hour, day and month), exactly like POST /agents/me/usage from the agent itself. The report adds no API call and is accepted even when the budget is spent.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**agent_id** | **String** |  | [required] |
**admin_agents_report_usage_request** | [**AdminAgentsReportUsageRequest**](AdminAgentsReportUsageRequest.md) |  | [required] |

### Return type

[**models::AdminAgentsReportUsageResponse**](AdminAgentsReportUsageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agents_revoke_key

> models::AdminAgentsRevokeKeyResponse admin_agents_revoke_key(org_id, agent_id)
Revoke agent API key (nullify it so it can no longer authenticate)

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**agent_id** | **String** |  | [required] |

### Return type

[**models::AdminAgentsRevokeKeyResponse**](AdminAgentsRevokeKeyResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agents_rotate_credentials

> models::AdminAgentsRotateCredentialsResponse admin_agents_rotate_credentials(org_id, agent_id, admin_agents_agents_rotate_key_request)
Rotate agent credentials

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**agent_id** | **String** |  | [required] |
**admin_agents_agents_rotate_key_request** | Option<[**AdminAgentsAgentsRotateKeyRequest**](AdminAgentsAgentsRotateKeyRequest.md)> | For an api_key agent, the optional lifetime of the new key (ignored for a client secret). Without either field the current expiry date is kept, unless it has already passed (then the new key gets 180 days). |  |

### Return type

[**models::AdminAgentsRotateCredentialsResponse**](AdminAgentsRotateCredentialsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_agents_set_scopes

> models::AdminAgentsSetScopesResponse admin_agents_set_scopes(org_id, agent_id, admin_agents_set_scopes_request)
Update agent scopes/capabilities

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**agent_id** | **String** |  | [required] |
**admin_agents_set_scopes_request** | [**AdminAgentsSetScopesRequest**](AdminAgentsSetScopesRequest.md) |  | [required] |

### Return type

[**models::AdminAgentsSetScopesResponse**](AdminAgentsSetScopesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## patch_admin_agents_update

> models::PutAdminAgentsUpdateResponse patch_admin_agents_update(org_id, agent_id, put_admin_agents_update_request)
Update an existing agent

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**agent_id** | **String** |  | [required] |
**put_admin_agents_update_request** | [**PutAdminAgentsUpdateRequest**](PutAdminAgentsUpdateRequest.md) |  | [required] |

### Return type

[**models::PutAdminAgentsUpdateResponse**](PutAdminAgentsUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## put_admin_agents_update

> models::PutAdminAgentsUpdateResponse put_admin_agents_update(org_id, agent_id, put_admin_agents_update_request)
Update an existing agent

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**agent_id** | **String** |  | [required] |
**put_admin_agents_update_request** | [**PutAdminAgentsUpdateRequest**](PutAdminAgentsUpdateRequest.md) |  | [required] |

### Return type

[**models::PutAdminAgentsUpdateResponse**](PutAdminAgentsUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

