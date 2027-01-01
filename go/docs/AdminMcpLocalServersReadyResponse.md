# AdminMcpLocalServersReadyResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Data** | Pointer to [**AdminMcpLocalServersReadyResponseData**](AdminMcpLocalServersReadyResponseData.md) |  | [optional] 
**ServerKey** | Pointer to **string** | lmsk_…: shown once. Set it as LUMOAUTH_MCP_SERVER_KEY. | [optional] 

## Methods

### NewAdminMcpLocalServersReadyResponse

`func NewAdminMcpLocalServersReadyResponse() *AdminMcpLocalServersReadyResponse`

NewAdminMcpLocalServersReadyResponse instantiates a new AdminMcpLocalServersReadyResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminMcpLocalServersReadyResponseWithDefaults

`func NewAdminMcpLocalServersReadyResponseWithDefaults() *AdminMcpLocalServersReadyResponse`

NewAdminMcpLocalServersReadyResponseWithDefaults instantiates a new AdminMcpLocalServersReadyResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetData

`func (o *AdminMcpLocalServersReadyResponse) GetData() AdminMcpLocalServersReadyResponseData`

GetData returns the Data field if non-nil, zero value otherwise.

### GetDataOk

`func (o *AdminMcpLocalServersReadyResponse) GetDataOk() (*AdminMcpLocalServersReadyResponseData, bool)`

GetDataOk returns a tuple with the Data field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetData

`func (o *AdminMcpLocalServersReadyResponse) SetData(v AdminMcpLocalServersReadyResponseData)`

SetData sets Data field to given value.

### HasData

`func (o *AdminMcpLocalServersReadyResponse) HasData() bool`

HasData returns a boolean if a field has been set.

### GetServerKey

`func (o *AdminMcpLocalServersReadyResponse) GetServerKey() string`

GetServerKey returns the ServerKey field if non-nil, zero value otherwise.

### GetServerKeyOk

`func (o *AdminMcpLocalServersReadyResponse) GetServerKeyOk() (*string, bool)`

GetServerKeyOk returns a tuple with the ServerKey field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetServerKey

`func (o *AdminMcpLocalServersReadyResponse) SetServerKey(v string)`

SetServerKey sets ServerKey field to given value.

### HasServerKey

`func (o *AdminMcpLocalServersReadyResponse) HasServerKey() bool`

HasServerKey returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


