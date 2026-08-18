#!/usr/bin/env python3
"""
生成符合北京时间 (UTC+8) 非工作时间规则的随机 Git 提交时间戳：
- 工作日 (周一至周五): 晚上 21:00 ~ 23:59 之间的随机时间。
  (若当天尚未到 21:00，则自动回退至前一天晚上的 21:00 ~ 23:59)
- 周末 (周六、周日): 下午 (14:00 ~ 18:00) 或 晚上 (20:00 ~ 23:59) 之间的随机时间。
输出格式: YYYY-MM-DD HH:MM:SS +0800 (带显式北京时区)
"""

import sys
import random
import datetime

def get_random_time(start_hour, end_hour, max_minute=59, max_second=59):
    hour = random.randint(start_hour, end_hour)
    minute = random.randint(0, max_minute)
    second = random.randint(0, max_second)
    return hour, minute, second

def get_offwork_datetime(base_dt=None):
    if base_dt is None:
        base_dt = datetime.datetime.now()
    
    # 0 = Monday, 6 = Sunday
    weekday = base_dt.weekday()
    
    if weekday in (5, 6):  # 周末 (周六/周日)
        if random.random() < 0.5:
            hour, minute, second = get_random_time(14, 18)
        else:
            hour, minute, second = get_random_time(20, 23)
        target_date = base_dt.date()
    else:  # 工作日 (周一至周五)
        if base_dt.hour < 21:
            target_date = base_dt.date() - datetime.timedelta(days=1)
        else:
            target_date = base_dt.date()
        hour, minute, second = get_random_time(21, 23)
    
    res = datetime.datetime(target_date.year, target_date.month, target_date.day, hour, minute, second)
    return res

if __name__ == '__main__':
    dt = get_offwork_datetime()
    formatted = dt.strftime('%Y-%m-%d %H:%M:%S +0800')
    if len(sys.argv) > 1 and sys.argv[1] == '--export':
        print(f'export GIT_AUTHOR_DATE="{formatted}"')
        print(f'export GIT_COMMITTER_DATE="{formatted}"')
    else:
        print(formatted)
