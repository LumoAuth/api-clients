# AdminAgentStopsAPI

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**adminAgentStopsKillSwitchTestLast**](AdminAgentStopsAPI.md#adminagentstopskillswitchtestlast) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops/kill-switch-test | Get the result of the last kill switch test
[**adminAgentStopsKillSwitchTestRun**](AdminAgentStopsAPI.md#adminagentstopskillswitchtestrun) | **POST** /orgs/{orgId}/api/v1/admin/agent-stops/kill-switch-test | Test the kill switch on a disposable agent
[**adminAgentStopsList**](AdminAgentStopsAPI.md#adminagentstopslist) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops | List the stops of agents
[**adminAgentStopsReport**](AdminAgentStopsAPI.md#adminagentstopsreport) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops/{stopId} | Get the containment report of one stop
[**adminAgentStopsRules**](AdminAgentStopsAPI.md#adminagentstopsrules) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops/rules | List the automatic stop rules
[**adminAgentStopsRulesUpdate**](AdminAgentStopsAPI.md#adminagentstopsrulesupdate) | **PUT** /orgs/{orgId}/api/v1/admin/agent-stops/rules | Change automatic stop rules


# **adminAgentStopsKillSwitchTestLast**
```swift
    open class func adminAgentStopsKillSwitchTestLast(orgId: String, completion: @escaping (_ data: AdminAgentStopsKillSwitchTestLastResponse?, _ error: Error?) -> Void)
```

Get the result of the last kill switch test

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 

// Get the result of the last kill switch test
AdminAgentStopsAPI.adminAgentStopsKillSwitchTestLast(orgId: orgId) { (response, error) in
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

[**AdminAgentStopsKillSwitchTestLastResponse**](AdminAgentStopsKillSwitchTestLastResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentStopsKillSwitchTestRun**
```swift
    open class func adminAgentStopsKillSwitchTestRun(orgId: String, completion: @escaping (_ data: AdminAgentStopsKillSwitchTestRunResponse?, _ error: Error?) -> Void)
```

Test the kill switch on a disposable agent

Creates a test agent, issues it a token, suspends it, checks that the token and the agent are refused, and deletes it. No real agent is touched. At most one test per organization per minute.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 

// Test the kill switch on a disposable agent
AdminAgentStopsAPI.adminAgentStopsKillSwitchTestRun(orgId: orgId) { (response, error) in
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

[**AdminAgentStopsKillSwitchTestRunResponse**](AdminAgentStopsKillSwitchTestRunResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentStopsList**
```swift
    open class func adminAgentStopsList(orgId: String, agentId: String? = nil, limit: Int? = nil, completion: @escaping (_ data: AdminAgentStopsListResponse?, _ error: Error?) -> Void)
```

List the stops of agents

Newest first: every use of the kill switch, every automatic stop and every deletion. Kill switch tests are left out unless an agent id of a test agent is given.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let agentId = "agentId_example" // String | Only the stops of this agent. (optional)
let limit = 987 // Int |  (optional) (default to 20)

// List the stops of agents
AdminAgentStopsAPI.adminAgentStopsList(orgId: orgId, agentId: agentId, limit: limit) { (response, error) in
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
 **agentId** | **String** | Only the stops of this agent. | [optional] 
 **limit** | **Int** |  | [optional] [default to 20]

### Return type

[**AdminAgentStopsListResponse**](AdminAgentStopsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentStopsReport**
```swift
    open class func adminAgentStopsReport(orgId: String, stopId: String, completion: @escaping (_ data: AdminAgentStopsReportResponse?, _ error: Error?) -> Void)
```

Get the containment report of one stop

What the stop ended, where it holds already, until when a token that was alive can still be accepted by a resource server that verifies it by itself, what LumoAuth admitted for the agent after the stop (this list should be empty) and what was reported after the stop.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let stopId = "stopId_example" // String | 

// Get the containment report of one stop
AdminAgentStopsAPI.adminAgentStopsReport(orgId: orgId, stopId: stopId) { (response, error) in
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
 **stopId** | **String** |  | 

### Return type

[**AdminAgentStopsReportResponse**](AdminAgentStopsReportResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentStopsRules**
```swift
    open class func adminAgentStopsRules(orgId: String, completion: @escaping (_ data: AdminAgentStopsRulesResponse?, _ error: Error?) -> Void)
```

List the automatic stop rules

Every rule with its threshold, its response (alert or suspend), the fixed window, the default and the range that the threshold may take.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 

// List the automatic stop rules
AdminAgentStopsAPI.adminAgentStopsRules(orgId: orgId) { (response, error) in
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

[**AdminAgentStopsRulesResponse**](AdminAgentStopsRulesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentStopsRulesUpdate**
```swift
    open class func adminAgentStopsRulesUpdate(orgId: String, adminAgentStopsRulesUpdateRequest: AdminAgentStopsRulesUpdateRequest, completion: @escaping (_ data: AdminAgentStopsRulesResponse?, _ error: Error?) -> Void)
```

Change automatic stop rules

Send only the rules to change. A rule that is not named keeps its setting. A threshold outside the rule's range is refused, and so is an unknown rule or field value. The change is written to the audit log.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let adminAgentStopsRulesUpdateRequest = AdminAgentStopsRulesUpdateRequest(rules: "TODO") // AdminAgentStopsRulesUpdateRequest | 

// Change automatic stop rules
AdminAgentStopsAPI.adminAgentStopsRulesUpdate(orgId: orgId, adminAgentStopsRulesUpdateRequest: adminAgentStopsRulesUpdateRequest) { (response, error) in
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
 **adminAgentStopsRulesUpdateRequest** | [**AdminAgentStopsRulesUpdateRequest**](AdminAgentStopsRulesUpdateRequest.md) |  | 

### Return type

[**AdminAgentStopsRulesResponse**](AdminAgentStopsRulesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

