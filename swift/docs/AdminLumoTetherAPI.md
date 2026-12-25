# AdminLumoTetherAPI

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**adminTetherDevicesApprove**](AdminLumoTetherAPI.md#admintetherdevicesapprove) | **POST** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/approve | Approve a Lumo Tether device
[**adminTetherDevicesGet**](AdminLumoTetherAPI.md#admintetherdevicesget) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId} | Get a Lumo Tether device
[**adminTetherDevicesInventory**](AdminLumoTetherAPI.md#admintetherdevicesinventory) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/inventory | List the inventory files of a Lumo Tether device
[**adminTetherDevicesInventoryChanges**](AdminLumoTetherAPI.md#admintetherdevicesinventorychanges) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/inventory/changes | List the inventory changes of a Lumo Tether device
[**adminTetherDevicesList**](AdminLumoTetherAPI.md#admintetherdeviceslist) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices | List Lumo Tether devices
[**adminTetherDevicesRevoke**](AdminLumoTetherAPI.md#admintetherdevicesrevoke) | **POST** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/revoke | Revoke a Lumo Tether device
[**adminTetherEventsList**](AdminLumoTetherAPI.md#admintethereventslist) | **GET** /orgs/{orgId}/api/v1/admin/tether/events | List coding agent events
[**adminTetherEventsListContent**](AdminLumoTetherAPI.md#admintethereventslistcontent) | **GET** /orgs/{orgId}/api/v1/admin/tether/events-with-content | List coding agent events with their content
[**adminTetherPolicyGet**](AdminLumoTetherAPI.md#admintetherpolicyget) | **GET** /orgs/{orgId}/api/v1/admin/tether/policy | Get the Lumo Tether collection policy
[**adminTetherPolicyUpdate**](AdminLumoTetherAPI.md#admintetherpolicyupdate) | **PUT** /orgs/{orgId}/api/v1/admin/tether/policy | Update the Lumo Tether collection policy
[**adminTetherRulesGet**](AdminLumoTetherAPI.md#admintetherrulesget) | **GET** /orgs/{orgId}/api/v1/admin/tether/rules | Get the Lumo Tether rules
[**adminTetherRulesReplace**](AdminLumoTetherAPI.md#admintetherrulesreplace) | **PUT** /orgs/{orgId}/api/v1/admin/tether/rules | Replace the Lumo Tether rules
[**adminTetherSessionsEvents**](AdminLumoTetherAPI.md#admintethersessionsevents) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id}/events | List the events of a session
[**adminTetherSessionsEventsContent**](AdminLumoTetherAPI.md#admintethersessionseventscontent) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id}/events-with-content | List the events of a session with their content
[**adminTetherSessionsGet**](AdminLumoTetherAPI.md#admintethersessionsget) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id} | Get a coding agent session
[**adminTetherSessionsList**](AdminLumoTetherAPI.md#admintethersessionslist) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions | List coding agent sessions
[**adminTetherSettingsGet**](AdminLumoTetherAPI.md#admintethersettingsget) | **GET** /orgs/{orgId}/api/v1/admin/tether/settings | Get the Lumo Tether settings
[**adminTetherSettingsUpdate**](AdminLumoTetherAPI.md#admintethersettingsupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/tether/settings | Update the Lumo Tether settings
[**adminTetherTokensCreate**](AdminLumoTetherAPI.md#admintethertokenscreate) | **POST** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens | Create a Lumo Tether enrollment token
[**adminTetherTokensDelete**](AdminLumoTetherAPI.md#admintethertokensdelete) | **DELETE** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens/{id} | Delete a Lumo Tether enrollment token
[**adminTetherTokensList**](AdminLumoTetherAPI.md#admintethertokenslist) | **GET** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens | List Lumo Tether enrollment tokens
[**adminTetherTokensRevoke**](AdminLumoTetherAPI.md#admintethertokensrevoke) | **POST** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens/{id}/revoke | Revoke a Lumo Tether enrollment token


# **adminTetherDevicesApprove**
```swift
    open class func adminTetherDevicesApprove(orgId: String, deviceId: String, completion: @escaping (_ data: AdminPoppyUpdateResponse?, _ error: Error?) -> Void)
```

Approve a Lumo Tether device

Accepts a device that waits for approval. It sends its records at its next sync.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let deviceId = "deviceId_example" // String | 

// Approve a Lumo Tether device
AdminLumoTetherAPI.adminTetherDevicesApprove(orgId: orgId, deviceId: deviceId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **deviceId** | **String** |  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherDevicesGet**
```swift
    open class func adminTetherDevicesGet(orgId: String, deviceId: String, completion: @escaping (_ data: AdminPoppyUpdateResponse?, _ error: Error?) -> Void)
```

Get a Lumo Tether device

One computer: its state, the people on it, and the coding tools that are used there.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let deviceId = "deviceId_example" // String | 

// Get a Lumo Tether device
AdminLumoTetherAPI.adminTetherDevicesGet(orgId: orgId, deviceId: deviceId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **deviceId** | **String** |  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherDevicesInventory**
```swift
    open class func adminTetherDevicesInventory(orgId: String, deviceId: String, page: Int? = nil, limit: Int? = nil, completion: @escaping (_ data: AdminTetherDevicesListResponse?, _ error: Error?) -> Void)
```

List the inventory files of a Lumo Tether device

The instruction, rules, settings, hook, permission and MCP files that the device reported, system-level files first, then by OS account and path. The inventory holds paths, hashes and facts. It never holds the content of a file or the value of a secret: `secret_vars` are the names of the variables, headers or options that hold one. A path is `sha256:<hex>` when the collection policy hashes paths. Files that the device has not reported within the organization's retention period are not returned.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let deviceId = "deviceId_example" // String | 
let page = 987 // Int |  (optional) (default to 1)
let limit = 987 // Int |  (optional) (default to 25)

// List the inventory files of a Lumo Tether device
AdminLumoTetherAPI.adminTetherDevicesInventory(orgId: orgId, deviceId: deviceId, page: page, limit: limit) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **deviceId** | **String** |  | 
 **page** | **Int** |  | [optional] [default to 1]
 **limit** | **Int** |  | [optional] [default to 25]

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherDevicesInventoryChanges**
```swift
    open class func adminTetherDevicesInventoryChanges(orgId: String, deviceId: String, page: Int? = nil, limit: Int? = nil, completion: @escaping (_ data: AdminTetherDevicesListResponse?, _ error: Error?) -> Void)
```

List the inventory changes of a Lumo Tether device

What differed between two reports of the device, newest first: a new file, a changed file, a removed file, each with its findings (a new hook, a switch to acting without asking, a changed API address, a new or changed MCP server). The first report of a device and OS account is the starting point and lists no change. `alerting` says that a finding of the change raises an alert. Changes older than the organization's retention period are not returned.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let deviceId = "deviceId_example" // String | 
let page = 987 // Int |  (optional) (default to 1)
let limit = 987 // Int |  (optional) (default to 25)

// List the inventory changes of a Lumo Tether device
AdminLumoTetherAPI.adminTetherDevicesInventoryChanges(orgId: orgId, deviceId: deviceId, page: page, limit: limit) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **deviceId** | **String** |  | 
 **page** | **Int** |  | [optional] [default to 1]
 **limit** | **Int** |  | [optional] [default to 25]

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherDevicesList**
```swift
    open class func adminTetherDevicesList(orgId: String, status: Status_adminTetherDevicesList? = nil, search: String? = nil, page: Int? = nil, limit: Int? = nil, completion: @escaping (_ data: AdminTetherDevicesListResponse?, _ error: Error?) -> Void)
```

List Lumo Tether devices

The computers that are enrolled in Lumo Tether, newest enrollment first.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let status = "status_example" // String |  (optional) (default to .all)
let search = "search_example" // String | Part of a host name, device ID, serial number, or of the name, email address or OS account of a person on the device. (optional)
let page = 987 // Int |  (optional) (default to 1)
let limit = 987 // Int |  (optional) (default to 25)

// List Lumo Tether devices
AdminLumoTetherAPI.adminTetherDevicesList(orgId: orgId, status: status, search: search, page: page, limit: limit) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **status** | **String** |  | [optional] [default to .all]
 **search** | **String** | Part of a host name, device ID, serial number, or of the name, email address or OS account of a person on the device. | [optional] 
 **page** | **Int** |  | [optional] [default to 1]
 **limit** | **Int** |  | [optional] [default to 25]

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherDevicesRevoke**
```swift
    open class func adminTetherDevicesRevoke(orgId: String, deviceId: String, completion: @escaping (_ data: AdminPoppyUpdateResponse?, _ error: Error?) -> Void)
```

Revoke a Lumo Tether device

Refuses every later request of the device. Another device can then enroll in its place. Its records stay. A device that is already revoked stays as it is.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let deviceId = "deviceId_example" // String | 

// Revoke a Lumo Tether device
AdminLumoTetherAPI.adminTetherDevicesRevoke(orgId: orgId, deviceId: deviceId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **deviceId** | **String** |  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherEventsList**
```swift
    open class func adminTetherEventsList(orgId: String, person: String? = nil, computer: String? = nil, repo: String? = nil, tool: Tool_adminTetherEventsList? = nil, kind: Kind_adminTetherEventsList? = nil, category: Category_adminTetherEventsList? = nil, risk: Risk_adminTetherEventsList? = nil, outcome: Outcome_adminTetherEventsList? = nil, from: Date? = nil, to: Date? = nil, cursor: String? = nil, limit: Int? = nil, completion: @escaping (_ data: AdminTetherSessionsEventsResponse?, _ error: Error?) -> Void)
```

List coding agent events

Prompts, commands, file changes and tool calls of every device, newest first, without content. Without `from`, the last 30 days. Times are UTC. Records older than the organization's retention period are never returned.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let person = "person_example" // String |  (optional)
let computer = "computer_example" // String |  (optional)
let repo = "repo_example" // String |  (optional)
let tool = "tool_example" // String |  (optional)
let kind = "kind_example" // String |  (optional)
let category = "category_example" // String |  (optional)
let risk = "risk_example" // String |  (optional)
let outcome = "outcome_example" // String | `blocked`: a rule stopped the action. `would_block` and `would_ask`: a rule matched and only recorded the action. `asked`: a rule put the action to a person or to the developer (the event carries `approval`). (optional)
let from = Date() // Date |  (optional)
let to = Date() // Date |  (optional)
let cursor = "cursor_example" // String | `next_cursor` of the previous answer. (optional)
let limit = 987 // Int |  (optional) (default to 25)

// List coding agent events
AdminLumoTetherAPI.adminTetherEventsList(orgId: orgId, person: person, computer: computer, repo: repo, tool: tool, kind: kind, category: category, risk: risk, outcome: outcome, from: from, to: to, cursor: cursor, limit: limit) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **person** | **String** |  | [optional] 
 **computer** | **String** |  | [optional] 
 **repo** | **String** |  | [optional] 
 **tool** | **String** |  | [optional] 
 **kind** | **String** |  | [optional] 
 **category** | **String** |  | [optional] 
 **risk** | **String** |  | [optional] 
 **outcome** | **String** | &#x60;blocked&#x60;: a rule stopped the action. &#x60;would_block&#x60; and &#x60;would_ask&#x60;: a rule matched and only recorded the action. &#x60;asked&#x60;: a rule put the action to a person or to the developer (the event carries &#x60;approval&#x60;). | [optional] 
 **from** | **Date** |  | [optional] 
 **to** | **Date** |  | [optional] 
 **cursor** | **String** | &#x60;next_cursor&#x60; of the previous answer. | [optional] 
 **limit** | **Int** |  | [optional] [default to 25]

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherEventsListContent**
```swift
    open class func adminTetherEventsListContent(orgId: String, person: String? = nil, computer: String? = nil, repo: String? = nil, tool: Tool_adminTetherEventsListContent? = nil, kind: Kind_adminTetherEventsListContent? = nil, category: Category_adminTetherEventsListContent? = nil, risk: Risk_adminTetherEventsListContent? = nil, outcome: Outcome_adminTetherEventsListContent? = nil, from: Date? = nil, to: Date? = nil, cursor: String? = nil, limit: Int? = nil, completion: @escaping (_ data: AdminTetherSessionsEventsResponse?, _ error: Error?) -> Void)
```

List coding agent events with their content

Like the list of events, with the recorded prompts, commands, inputs and outputs, and with the same filters. Needs the permission `tether.view-content` and the scope `admin:tether-content:read`. Each request is written to the audit log.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let person = "person_example" // String |  (optional)
let computer = "computer_example" // String |  (optional)
let repo = "repo_example" // String |  (optional)
let tool = "tool_example" // String |  (optional)
let kind = "kind_example" // String |  (optional)
let category = "category_example" // String |  (optional)
let risk = "risk_example" // String |  (optional)
let outcome = "outcome_example" // String | As on the list of events. (optional)
let from = Date() // Date |  (optional)
let to = Date() // Date |  (optional)
let cursor = "cursor_example" // String |  (optional)
let limit = 987 // Int |  (optional) (default to 25)

// List coding agent events with their content
AdminLumoTetherAPI.adminTetherEventsListContent(orgId: orgId, person: person, computer: computer, repo: repo, tool: tool, kind: kind, category: category, risk: risk, outcome: outcome, from: from, to: to, cursor: cursor, limit: limit) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **person** | **String** |  | [optional] 
 **computer** | **String** |  | [optional] 
 **repo** | **String** |  | [optional] 
 **tool** | **String** |  | [optional] 
 **kind** | **String** |  | [optional] 
 **category** | **String** |  | [optional] 
 **risk** | **String** |  | [optional] 
 **outcome** | **String** | As on the list of events. | [optional] 
 **from** | **Date** |  | [optional] 
 **to** | **Date** |  | [optional] 
 **cursor** | **String** |  | [optional] 
 **limit** | **Int** |  | [optional] [default to 25]

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherPolicyGet**
```swift
    open class func adminTetherPolicyGet(orgId: String, completion: @escaping (_ data: AdminPoppyUpdateResponse?, _ error: Error?) -> Void)
```

Get the Lumo Tether collection policy

What Lumo Tether records on developers' computers. The rules have their own endpoint; both share one version number.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 

// Get the Lumo Tether collection policy
AdminLumoTetherAPI.adminTetherPolicyGet(orgId: orgId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherPolicyUpdate**
```swift
    open class func adminTetherPolicyUpdate(orgId: String, adminTetherPolicyUpdateRequest: AdminTetherPolicyUpdateRequest, completion: @escaping (_ data: AdminPoppyUpdateResponse?, _ error: Error?) -> Void)
```

Update the Lumo Tether collection policy

Send the settings that change; a setting that is not sent keeps its value. Devices apply the new version at their next sync. Tell your developers before you record what they type: in some countries the law or a works council requires it.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let adminTetherPolicyUpdateRequest = AdminTetherPolicyUpdateRequest(version: 123, categories: "TODO", limits: AdminTetherPolicyUpdateRequestLimits(fieldBytes: 123, promptBytes: 123), redaction: AdminTetherPolicyUpdateRequestRedaction(builtin: false, patterns: [AdminTetherPolicyUpdateRequestRedactionPatternsItem(name: "name_example", regex: "regex_example")]), paths: AdminTetherPolicyUpdateRequestPaths(hash: false, excludeContent: ["excludeContent_example"]), tools: "TODO", notice: AdminTetherPolicyUpdateRequestNotice(enabled: false)) // AdminTetherPolicyUpdateRequest | 

// Update the Lumo Tether collection policy
AdminLumoTetherAPI.adminTetherPolicyUpdate(orgId: orgId, adminTetherPolicyUpdateRequest: adminTetherPolicyUpdateRequest) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **adminTetherPolicyUpdateRequest** | [**AdminTetherPolicyUpdateRequest**](AdminTetherPolicyUpdateRequest.md) |  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherRulesGet**
```swift
    open class func adminTetherRulesGet(orgId: String, completion: @escaping (_ data: AdminPoppyUpdateResponse?, _ error: Error?) -> Void)
```

Get the Lumo Tether rules

The rules that devices apply before a coding agent runs a tool, in order: the first enabled rule that matches decides.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 

// Get the Lumo Tether rules
AdminLumoTetherAPI.adminTetherRulesGet(orgId: orgId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherRulesReplace**
```swift
    open class func adminTetherRulesReplace(orgId: String, adminTetherRulesReplaceRequest: AdminTetherRulesReplaceRequest, completion: @escaping (_ data: AdminPoppyUpdateResponse?, _ error: Error?) -> Void)
```

Replace the Lumo Tether rules

Replaces the whole list of rules. A rule that is not in `list` is deleted. Keep the `id` of a rule to keep its history; a rule without one gets a new ID. A rule that keeps its `id` and its `effect` also keeps `severity`, `mode`, `monitor_until` and `approver` when they are not sent. The settings of the rule set (`fail`, `message`, `mode`, `monitor_until`, `ask_seconds`) keep their stored value when they are not sent. Devices apply the new version at their next sync. Whether a Deny rule blocks an action also depends on the plan and the device seats: see `mode` in the settings.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let adminTetherRulesReplaceRequest = AdminTetherRulesReplaceRequest(version: 123, fail: "fail_example", message: "message_example", mode: "mode_example", monitorUntil: Date(), askSeconds: 123, list: [AdminTetherRulesReplaceRequestListItem(id: "id_example", name: "name_example", effect: "effect_example", enabled: false, severity: "severity_example", mode: "mode_example", monitorUntil: Date(), approver: "TODO", match: "TODO", message: "message_example")]) // AdminTetherRulesReplaceRequest | 

// Replace the Lumo Tether rules
AdminLumoTetherAPI.adminTetherRulesReplace(orgId: orgId, adminTetherRulesReplaceRequest: adminTetherRulesReplaceRequest) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **adminTetherRulesReplaceRequest** | [**AdminTetherRulesReplaceRequest**](AdminTetherRulesReplaceRequest.md) |  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherSessionsEvents**
```swift
    open class func adminTetherSessionsEvents(orgId: String, id: String, cursor: String? = nil, completion: @escaping (_ data: AdminTetherSessionsEventsResponse?, _ error: Error?) -> Void)
```

List the events of a session

What happened in a session, oldest first, 100 events at a time, without content. `has_content` says that content was recorded.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let id = "id_example" // String | 
let cursor = "cursor_example" // String | `next_cursor` of the previous answer. (optional)

// List the events of a session
AdminLumoTetherAPI.adminTetherSessionsEvents(orgId: orgId, id: id, cursor: cursor) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **id** | **String** |  | 
 **cursor** | **String** | &#x60;next_cursor&#x60; of the previous answer. | [optional] 

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherSessionsEventsContent**
```swift
    open class func adminTetherSessionsEventsContent(orgId: String, id: String, cursor: String? = nil, completion: @escaping (_ data: AdminTetherSessionsEventsResponse?, _ error: Error?) -> Void)
```

List the events of a session with their content

Like the events of a session, with the recorded prompts, commands, inputs and outputs. Needs the permission `tether.view-content` and the scope `admin:tether-content:read`. Each request is written to the audit log.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let id = "id_example" // String | 
let cursor = "cursor_example" // String | `next_cursor` of the previous answer. (optional)

// List the events of a session with their content
AdminLumoTetherAPI.adminTetherSessionsEventsContent(orgId: orgId, id: id, cursor: cursor) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **id** | **String** |  | 
 **cursor** | **String** | &#x60;next_cursor&#x60; of the previous answer. | [optional] 

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherSessionsGet**
```swift
    open class func adminTetherSessionsGet(orgId: String, id: String, completion: @escaping (_ data: AdminPoppyUpdateResponse?, _ error: Error?) -> Void)
```

Get a coding agent session

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let id = "id_example" // String | 

// Get a coding agent session
AdminLumoTetherAPI.adminTetherSessionsGet(orgId: orgId, id: id) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **id** | **String** |  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherSessionsList**
```swift
    open class func adminTetherSessionsList(orgId: String, person: String? = nil, computer: String? = nil, repo: String? = nil, tool: Tool_adminTetherSessionsList? = nil, from: Date? = nil, to: Date? = nil, page: Int? = nil, limit: Int? = nil, completion: @escaping (_ data: AdminTetherDevicesListResponse?, _ error: Error?) -> Void)
```

List coding agent sessions

The sessions of coding agents, latest activity first. Times are UTC. Records older than the organization's retention period are never returned.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let person = "person_example" // String | Part of a name, an email address or an OS account. (optional)
let computer = "computer_example" // String | Part of a host name, or a device ID. (optional)
let repo = "repo_example" // String |  (optional)
let tool = "tool_example" // String |  (optional)
let from = Date() // Date | First day. (optional)
let to = Date() // Date | Last day, included. (optional)
let page = 987 // Int |  (optional) (default to 1)
let limit = 987 // Int |  (optional) (default to 25)

// List coding agent sessions
AdminLumoTetherAPI.adminTetherSessionsList(orgId: orgId, person: person, computer: computer, repo: repo, tool: tool, from: from, to: to, page: page, limit: limit) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **person** | **String** | Part of a name, an email address or an OS account. | [optional] 
 **computer** | **String** | Part of a host name, or a device ID. | [optional] 
 **repo** | **String** |  | [optional] 
 **tool** | **String** |  | [optional] 
 **from** | **Date** | First day. | [optional] 
 **to** | **Date** | Last day, included. | [optional] 
 **page** | **Int** |  | [optional] [default to 1]
 **limit** | **Int** |  | [optional] [default to 25]

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherSettingsGet**
```swift
    open class func adminTetherSettingsGet(orgId: String, completion: @escaping (_ data: AdminTetherSettingsGetResponse?, _ error: Error?) -> Void)
```

Get the Lumo Tether settings

Whether a new device waits for approval, how long records are kept, whether rules deny or only record now, and how many devices may enroll. The mode and the device numbers follow the plan and the device seats; they are read-only here.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 

// Get the Lumo Tether settings
AdminLumoTetherAPI.adminTetherSettingsGet(orgId: orgId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 

### Return type

[**AdminTetherSettingsGetResponse**](AdminTetherSettingsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherSettingsUpdate**
```swift
    open class func adminTetherSettingsUpdate(orgId: String, adminTetherSettingsUpdateRequest: AdminTetherSettingsUpdateRequest, completion: @escaping (_ data: AdminPoppyUpdateResponse?, _ error: Error?) -> Void)
```

Update the Lumo Tether settings

A setting that is not sent keeps its value. A shorter retention period deletes older records the next night; they cannot be restored. Switching approval off does not approve the devices that already wait.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let adminTetherSettingsUpdateRequest = AdminTetherSettingsUpdateRequest(requireDeviceApproval: false, retentionDays: 123) // AdminTetherSettingsUpdateRequest | 

// Update the Lumo Tether settings
AdminLumoTetherAPI.adminTetherSettingsUpdate(orgId: orgId, adminTetherSettingsUpdateRequest: adminTetherSettingsUpdateRequest) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **adminTetherSettingsUpdateRequest** | [**AdminTetherSettingsUpdateRequest**](AdminTetherSettingsUpdateRequest.md) |  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherTokensCreate**
```swift
    open class func adminTetherTokensCreate(orgId: String, adminTetherTokensCreateRequest: AdminTetherTokensCreateRequest, completion: @escaping (_ data: AdminPoppyUpdateResponse?, _ error: Error?) -> Void)
```

Create a Lumo Tether enrollment token

A computer enrolls with the token without anyone signing in. The answer holds the token; it cannot be read again.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let adminTetherTokensCreateRequest = AdminTetherTokensCreateRequest(name: "name_example", expiresInDays: 123, maxUses: 123) // AdminTetherTokensCreateRequest | 

// Create a Lumo Tether enrollment token
AdminLumoTetherAPI.adminTetherTokensCreate(orgId: orgId, adminTetherTokensCreateRequest: adminTetherTokensCreateRequest) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **adminTetherTokensCreateRequest** | [**AdminTetherTokensCreateRequest**](AdminTetherTokensCreateRequest.md) |  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherTokensDelete**
```swift
    open class func adminTetherTokensDelete(orgId: String, id: String, completion: @escaping (_ data: MessageResponse?, _ error: Error?) -> Void)
```

Delete a Lumo Tether enrollment token

Removes a token that was revoked or has expired from the list. A token that can still enroll computers is refused: revoke it first. Computers that the token enrolled stay enrolled.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let id = "id_example" // String | 

// Delete a Lumo Tether enrollment token
AdminLumoTetherAPI.adminTetherTokensDelete(orgId: orgId, id: id) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **id** | **String** |  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherTokensList**
```swift
    open class func adminTetherTokensList(orgId: String, page: Int? = nil, limit: Int? = nil, completion: @escaping (_ data: AdminTetherDevicesListResponse?, _ error: Error?) -> Void)
```

List Lumo Tether enrollment tokens

The enrollment tokens, newest first. The token itself is never returned here, only its first characters.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let page = 987 // Int |  (optional) (default to 1)
let limit = 987 // Int |  (optional) (default to 25)

// List Lumo Tether enrollment tokens
AdminLumoTetherAPI.adminTetherTokensList(orgId: orgId, page: page, limit: limit) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **page** | **Int** |  | [optional] [default to 1]
 **limit** | **Int** |  | [optional] [default to 25]

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherTokensRevoke**
```swift
    open class func adminTetherTokensRevoke(orgId: String, id: String, completion: @escaping (_ data: AdminPoppyUpdateResponse?, _ error: Error?) -> Void)
```

Revoke a Lumo Tether enrollment token

No more computers can enroll with the token. Computers that it enrolled stay enrolled.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let id = "id_example" // String | 

// Revoke a Lumo Tether enrollment token
AdminLumoTetherAPI.adminTetherTokensRevoke(orgId: orgId, id: id) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **id** | **String** |  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

