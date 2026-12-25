# \AdminLumoTetherApi

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**admin_tether_devices_approve**](AdminLumoTetherApi.md#admin_tether_devices_approve) | **POST** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/approve | Approve a Lumo Tether device
[**admin_tether_devices_get**](AdminLumoTetherApi.md#admin_tether_devices_get) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId} | Get a Lumo Tether device
[**admin_tether_devices_inventory**](AdminLumoTetherApi.md#admin_tether_devices_inventory) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/inventory | List the inventory files of a Lumo Tether device
[**admin_tether_devices_inventory_changes**](AdminLumoTetherApi.md#admin_tether_devices_inventory_changes) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/inventory/changes | List the inventory changes of a Lumo Tether device
[**admin_tether_devices_list**](AdminLumoTetherApi.md#admin_tether_devices_list) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices | List Lumo Tether devices
[**admin_tether_devices_revoke**](AdminLumoTetherApi.md#admin_tether_devices_revoke) | **POST** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/revoke | Revoke a Lumo Tether device
[**admin_tether_events_list**](AdminLumoTetherApi.md#admin_tether_events_list) | **GET** /orgs/{orgId}/api/v1/admin/tether/events | List coding agent events
[**admin_tether_events_list_content**](AdminLumoTetherApi.md#admin_tether_events_list_content) | **GET** /orgs/{orgId}/api/v1/admin/tether/events-with-content | List coding agent events with their content
[**admin_tether_policy_get**](AdminLumoTetherApi.md#admin_tether_policy_get) | **GET** /orgs/{orgId}/api/v1/admin/tether/policy | Get the Lumo Tether collection policy
[**admin_tether_policy_update**](AdminLumoTetherApi.md#admin_tether_policy_update) | **PUT** /orgs/{orgId}/api/v1/admin/tether/policy | Update the Lumo Tether collection policy
[**admin_tether_rules_get**](AdminLumoTetherApi.md#admin_tether_rules_get) | **GET** /orgs/{orgId}/api/v1/admin/tether/rules | Get the Lumo Tether rules
[**admin_tether_rules_replace**](AdminLumoTetherApi.md#admin_tether_rules_replace) | **PUT** /orgs/{orgId}/api/v1/admin/tether/rules | Replace the Lumo Tether rules
[**admin_tether_sessions_events**](AdminLumoTetherApi.md#admin_tether_sessions_events) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id}/events | List the events of a session
[**admin_tether_sessions_events_content**](AdminLumoTetherApi.md#admin_tether_sessions_events_content) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id}/events-with-content | List the events of a session with their content
[**admin_tether_sessions_get**](AdminLumoTetherApi.md#admin_tether_sessions_get) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id} | Get a coding agent session
[**admin_tether_sessions_list**](AdminLumoTetherApi.md#admin_tether_sessions_list) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions | List coding agent sessions
[**admin_tether_settings_get**](AdminLumoTetherApi.md#admin_tether_settings_get) | **GET** /orgs/{orgId}/api/v1/admin/tether/settings | Get the Lumo Tether settings
[**admin_tether_settings_update**](AdminLumoTetherApi.md#admin_tether_settings_update) | **PATCH** /orgs/{orgId}/api/v1/admin/tether/settings | Update the Lumo Tether settings
[**admin_tether_tokens_create**](AdminLumoTetherApi.md#admin_tether_tokens_create) | **POST** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens | Create a Lumo Tether enrollment token
[**admin_tether_tokens_delete**](AdminLumoTetherApi.md#admin_tether_tokens_delete) | **DELETE** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens/{id} | Delete a Lumo Tether enrollment token
[**admin_tether_tokens_list**](AdminLumoTetherApi.md#admin_tether_tokens_list) | **GET** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens | List Lumo Tether enrollment tokens
[**admin_tether_tokens_revoke**](AdminLumoTetherApi.md#admin_tether_tokens_revoke) | **POST** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens/{id}/revoke | Revoke a Lumo Tether enrollment token



## admin_tether_devices_approve

> models::AdminPoppyUpdateResponse admin_tether_devices_approve(org_id, device_id)
Approve a Lumo Tether device

Accepts a device that waits for approval. It sends its records at its next sync.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**device_id** | **String** |  | [required] |

### Return type

[**models::AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_devices_get

> models::AdminPoppyUpdateResponse admin_tether_devices_get(org_id, device_id)
Get a Lumo Tether device

One computer: its state, the people on it, and the coding tools that are used there.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**device_id** | **String** |  | [required] |

### Return type

[**models::AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_devices_inventory

> models::AdminTetherDevicesListResponse admin_tether_devices_inventory(org_id, device_id, page, limit)
List the inventory files of a Lumo Tether device

The instruction, rules, settings, hook, permission and MCP files that the device reported, system-level files first, then by OS account and path. The inventory holds paths, hashes and facts. It never holds the content of a file or the value of a secret: `secret_vars` are the names of the variables, headers or options that hold one. A path is `sha256:<hex>` when the collection policy hashes paths. Files that the device has not reported within the organization's retention period are not returned.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**device_id** | **String** |  | [required] |
**page** | Option<**i32**> |  |  |[default to 1]
**limit** | Option<**i32**> |  |  |[default to 25]

### Return type

[**models::AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_devices_inventory_changes

> models::AdminTetherDevicesListResponse admin_tether_devices_inventory_changes(org_id, device_id, page, limit)
List the inventory changes of a Lumo Tether device

What differed between two reports of the device, newest first: a new file, a changed file, a removed file, each with its findings (a new hook, a switch to acting without asking, a changed API address, a new or changed MCP server). The first report of a device and OS account is the starting point and lists no change. `alerting` says that a finding of the change raises an alert. Changes older than the organization's retention period are not returned.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**device_id** | **String** |  | [required] |
**page** | Option<**i32**> |  |  |[default to 1]
**limit** | Option<**i32**> |  |  |[default to 25]

### Return type

[**models::AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_devices_list

> models::AdminTetherDevicesListResponse admin_tether_devices_list(org_id, status, search, page, limit)
List Lumo Tether devices

The computers that are enrolled in Lumo Tether, newest enrollment first.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**status** | Option<**String**> |  |  |[default to all]
**search** | Option<**String**> | Part of a host name, device ID, serial number, or of the name, email address or OS account of a person on the device. |  |
**page** | Option<**i32**> |  |  |[default to 1]
**limit** | Option<**i32**> |  |  |[default to 25]

### Return type

[**models::AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_devices_revoke

> models::AdminPoppyUpdateResponse admin_tether_devices_revoke(org_id, device_id)
Revoke a Lumo Tether device

Refuses every later request of the device. Another device can then enroll in its place. Its records stay. A device that is already revoked stays as it is.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**device_id** | **String** |  | [required] |

### Return type

[**models::AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_events_list

> models::AdminTetherSessionsEventsResponse admin_tether_events_list(org_id, person, computer, repo, tool, kind, category, risk, outcome, from, to, cursor, limit)
List coding agent events

Prompts, commands, file changes and tool calls of every device, newest first, without content. Without `from`, the last 30 days. Times are UTC. Records older than the organization's retention period are never returned.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**person** | Option<**String**> |  |  |
**computer** | Option<**String**> |  |  |
**repo** | Option<**String**> |  |  |
**tool** | Option<**String**> |  |  |
**kind** | Option<**String**> |  |  |
**category** | Option<**String**> |  |  |
**risk** | Option<**String**> |  |  |
**outcome** | Option<**String**> | `blocked`: a rule stopped the action. `would_block` and `would_ask`: a rule matched and only recorded the action. `asked`: a rule put the action to a person or to the developer (the event carries `approval`). |  |
**from** | Option<**String**> |  |  |
**to** | Option<**String**> |  |  |
**cursor** | Option<**String**> | `next_cursor` of the previous answer. |  |
**limit** | Option<**i32**> |  |  |[default to 25]

### Return type

[**models::AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_events_list_content

> models::AdminTetherSessionsEventsResponse admin_tether_events_list_content(org_id, person, computer, repo, tool, kind, category, risk, outcome, from, to, cursor, limit)
List coding agent events with their content

Like the list of events, with the recorded prompts, commands, inputs and outputs, and with the same filters. Needs the permission `tether.view-content` and the scope `admin:tether-content:read`. Each request is written to the audit log.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**person** | Option<**String**> |  |  |
**computer** | Option<**String**> |  |  |
**repo** | Option<**String**> |  |  |
**tool** | Option<**String**> |  |  |
**kind** | Option<**String**> |  |  |
**category** | Option<**String**> |  |  |
**risk** | Option<**String**> |  |  |
**outcome** | Option<**String**> | As on the list of events. |  |
**from** | Option<**String**> |  |  |
**to** | Option<**String**> |  |  |
**cursor** | Option<**String**> |  |  |
**limit** | Option<**i32**> |  |  |[default to 25]

### Return type

[**models::AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_policy_get

> models::AdminPoppyUpdateResponse admin_tether_policy_get(org_id)
Get the Lumo Tether collection policy

What Lumo Tether records on developers' computers. The rules have their own endpoint; both share one version number.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |

### Return type

[**models::AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_policy_update

> models::AdminPoppyUpdateResponse admin_tether_policy_update(org_id, admin_tether_policy_update_request)
Update the Lumo Tether collection policy

Send the settings that change; a setting that is not sent keeps its value. Devices apply the new version at their next sync. Tell your developers before you record what they type: in some countries the law or a works council requires it.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**admin_tether_policy_update_request** | [**AdminTetherPolicyUpdateRequest**](AdminTetherPolicyUpdateRequest.md) |  | [required] |

### Return type

[**models::AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_rules_get

> models::AdminPoppyUpdateResponse admin_tether_rules_get(org_id)
Get the Lumo Tether rules

The rules that devices apply before a coding agent runs a tool, in order: the first enabled rule that matches decides.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |

### Return type

[**models::AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_rules_replace

> models::AdminPoppyUpdateResponse admin_tether_rules_replace(org_id, admin_tether_rules_replace_request)
Replace the Lumo Tether rules

Replaces the whole list of rules. A rule that is not in `list` is deleted. Keep the `id` of a rule to keep its history; a rule without one gets a new ID. A rule that keeps its `id` and its `effect` also keeps `severity`, `mode`, `monitor_until` and `approver` when they are not sent. The settings of the rule set (`fail`, `message`, `mode`, `monitor_until`, `ask_seconds`) keep their stored value when they are not sent. Devices apply the new version at their next sync. Whether a Deny rule blocks an action also depends on the plan and the device seats: see `mode` in the settings.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**admin_tether_rules_replace_request** | [**AdminTetherRulesReplaceRequest**](AdminTetherRulesReplaceRequest.md) |  | [required] |

### Return type

[**models::AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_sessions_events

> models::AdminTetherSessionsEventsResponse admin_tether_sessions_events(org_id, id, cursor)
List the events of a session

What happened in a session, oldest first, 100 events at a time, without content. `has_content` says that content was recorded.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**id** | **String** |  | [required] |
**cursor** | Option<**String**> | `next_cursor` of the previous answer. |  |

### Return type

[**models::AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_sessions_events_content

> models::AdminTetherSessionsEventsResponse admin_tether_sessions_events_content(org_id, id, cursor)
List the events of a session with their content

Like the events of a session, with the recorded prompts, commands, inputs and outputs. Needs the permission `tether.view-content` and the scope `admin:tether-content:read`. Each request is written to the audit log.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**id** | **String** |  | [required] |
**cursor** | Option<**String**> | `next_cursor` of the previous answer. |  |

### Return type

[**models::AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_sessions_get

> models::AdminPoppyUpdateResponse admin_tether_sessions_get(org_id, id)
Get a coding agent session

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**id** | **String** |  | [required] |

### Return type

[**models::AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_sessions_list

> models::AdminTetherDevicesListResponse admin_tether_sessions_list(org_id, person, computer, repo, tool, from, to, page, limit)
List coding agent sessions

The sessions of coding agents, latest activity first. Times are UTC. Records older than the organization's retention period are never returned.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**person** | Option<**String**> | Part of a name, an email address or an OS account. |  |
**computer** | Option<**String**> | Part of a host name, or a device ID. |  |
**repo** | Option<**String**> |  |  |
**tool** | Option<**String**> |  |  |
**from** | Option<**String**> | First day. |  |
**to** | Option<**String**> | Last day, included. |  |
**page** | Option<**i32**> |  |  |[default to 1]
**limit** | Option<**i32**> |  |  |[default to 25]

### Return type

[**models::AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_settings_get

> models::AdminTetherSettingsGetResponse admin_tether_settings_get(org_id)
Get the Lumo Tether settings

Whether a new device waits for approval, how long records are kept, whether rules deny or only record now, and how many devices may enroll. The mode and the device numbers follow the plan and the device seats; they are read-only here.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |

### Return type

[**models::AdminTetherSettingsGetResponse**](AdminTetherSettingsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_settings_update

> models::AdminPoppyUpdateResponse admin_tether_settings_update(org_id, admin_tether_settings_update_request)
Update the Lumo Tether settings

A setting that is not sent keeps its value. A shorter retention period deletes older records the next night; they cannot be restored. Switching approval off does not approve the devices that already wait.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**admin_tether_settings_update_request** | [**AdminTetherSettingsUpdateRequest**](AdminTetherSettingsUpdateRequest.md) |  | [required] |

### Return type

[**models::AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_tokens_create

> models::AdminPoppyUpdateResponse admin_tether_tokens_create(org_id, admin_tether_tokens_create_request)
Create a Lumo Tether enrollment token

A computer enrolls with the token without anyone signing in. The answer holds the token; it cannot be read again.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**admin_tether_tokens_create_request** | [**AdminTetherTokensCreateRequest**](AdminTetherTokensCreateRequest.md) |  | [required] |

### Return type

[**models::AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_tokens_delete

> models::MessageResponse admin_tether_tokens_delete(org_id, id)
Delete a Lumo Tether enrollment token

Removes a token that was revoked or has expired from the list. A token that can still enroll computers is refused: revoke it first. Computers that the token enrolled stay enrolled.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**id** | **String** |  | [required] |

### Return type

[**models::MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_tokens_list

> models::AdminTetherDevicesListResponse admin_tether_tokens_list(org_id, page, limit)
List Lumo Tether enrollment tokens

The enrollment tokens, newest first. The token itself is never returned here, only its first characters.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**page** | Option<**i32**> |  |  |[default to 1]
**limit** | Option<**i32**> |  |  |[default to 25]

### Return type

[**models::AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## admin_tether_tokens_revoke

> models::AdminPoppyUpdateResponse admin_tether_tokens_revoke(org_id, id)
Revoke a Lumo Tether enrollment token

No more computers can enroll with the token. Computers that it enrolled stay enrolled.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**org_id** | **String** |  | [required] |
**id** | **String** |  | [required] |

### Return type

[**models::AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

